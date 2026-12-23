use std::collections::HashMap;

use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, Value};

use crate::config::{Config, PartialConfig, TomlVersion, parse_key_path};
use crate::directives::{DocumentDirectives, ScopeStep};
use crate::format::{
    effective_table_position, strip_decor_from_rendered_value, value_single_line_repr, visual_width,
};

pub(crate) struct ReshapeRules {
    table_depth: Option<usize>,
    expand_tables: Vec<Vec<String>>,
    collapse_tables: Vec<Vec<String>>,
}

impl ReshapeRules {
    fn from_config(config: &Config) -> Self {
        let expand_tables = config
            .expand_tables
            .iter()
            .filter_map(|raw| parse_key_path(raw).ok())
            .collect();
        let collapse_tables = config
            .collapse_tables
            .iter()
            .filter_map(|raw| parse_key_path(raw).ok())
            .collect();
        Self {
            table_depth: config.table_depth,
            expand_tables,
            collapse_tables,
        }
    }

    fn is_noop(&self, directives: &DocumentDirectives) -> bool {
        let any_directive_reshape = directives.doc.table_depth.is_some()
            || directives.doc.expand_tables.is_some()
            || directives.doc.collapse_tables.is_some()
            || directives.tables.values().any(|d| {
                d.table_depth.is_some() || d.expand_tables.is_some() || d.collapse_tables.is_some()
            })
            || directives.entries.values().any(|d| {
                d.table_depth.is_some() || d.expand_tables.is_some() || d.collapse_tables.is_some()
            });
        self.table_depth.is_none()
            && self.expand_tables.is_empty()
            && self.collapse_tables.is_empty()
            && !any_directive_reshape
    }

    /// Return `Some(true)` to collapse, `Some(false)` to expand, or `None` to leave unchanged.
    ///
    /// Precedence:
    /// 1. Explicit CLI flags (`cli.collapse_tables` / `cli.expand_tables` / `cli.table_depth`)
    /// 2. Inline **Comment Directives** scoped to `scope_path` (or ancestors)
    /// 3. Document-level config (`collapse_tables` / `expand_tables` / `table_depth`)
    ///
    /// Within each layer, nearest ancestor match wins and `collapse_tables` wins same-depth ties.
    fn should_collapse(
        &self,
        path: &[String],
        scope_path: &[ScopeStep],
        directives: &DocumentDirectives,
        cli: &PartialConfig,
    ) -> Option<bool> {
        let dir = directives.effective_table_directive(scope_path);
        let cli_has_reshape = cli.table_depth.is_some()
            || cli.expand_tables.is_some()
            || cli.collapse_tables.is_some();
        if dir.disabled == Some(true) && !cli_has_reshape {
            return None;
        }

        // Check CLI explicit expand/collapse lists first.
        if let Some(ref cli_collapse) = cli.collapse_tables
            && let Some(true) = match_list_only(path, cli_collapse, &[])
        {
            return Some(true);
        }
        if let Some(ref cli_expand) = cli.expand_tables
            && let Some(false) = match_list_only(path, &[], cli_expand)
        {
            return Some(false);
        }

        // Check directive-level expand/collapse lists on this scope (when not overridden by CLI lists).
        if cli.collapse_tables.is_none()
            && let Some(ref d_collapse) = dir.collapse_tables
            && matches_path_list(path, d_collapse)
        {
            return Some(true);
        }
        if cli.expand_tables.is_none()
            && let Some(ref d_expand) = dir.expand_tables
            && matches_path_list(path, d_expand)
        {
            return Some(false);
        }

        // Check config-level expand/collapse lists (nearest ancestor wins, collapse wins ties).
        for depth in (1..=path.len()).rev() {
            let prefix = &path[..depth];
            if self.collapse_tables.iter().any(|p| p.as_slice() == prefix) {
                return Some(true);
            }
            if self.expand_tables.iter().any(|p| p.as_slice() == prefix) {
                return Some(false);
            }
        }

        let effective_depth = cli.table_depth.or(dir.table_depth).or(self.table_depth);
        effective_depth.map(|target| path.len() > target)
    }

    /// Return true if any active `expand_tables` entry is a strict descendant of `path`.
    fn has_expand_descendant(
        &self,
        path: &[String],
        directives: &DocumentDirectives,
        cli: &PartialConfig,
    ) -> bool {
        if self
            .expand_tables
            .iter()
            .any(|p| p.len() > path.len() && p[..path.len()] == *path)
        {
            return true;
        }
        if cli.expand_tables.is_none() {
            for dir in directives
                .tables
                .values()
                .chain(directives.entries.values())
            {
                if let Some(ref list) = dir.expand_tables
                    && list
                        .iter()
                        .filter_map(|r| parse_key_path(r).ok())
                        .any(|p| p.len() > path.len() && p[..path.len()] == *path)
                {
                    return true;
                }
            }
        }
        false
    }
}

fn matches_path_list(path: &[String], raw_list: &[String]) -> bool {
    let parsed: Vec<Vec<String>> = raw_list
        .iter()
        .filter_map(|r| parse_key_path(r).ok())
        .collect();
    for depth in (1..=path.len()).rev() {
        let prefix = &path[..depth];
        if parsed.iter().any(|p| p.as_slice() == prefix) {
            return true;
        }
    }
    false
}

fn match_list_only(
    path: &[String],
    collapse_raw: &[String],
    expand_raw: &[String],
) -> Option<bool> {
    let collapse: Vec<Vec<String>> = collapse_raw
        .iter()
        .filter_map(|r| parse_key_path(r).ok())
        .collect();
    let expand: Vec<Vec<String>> = expand_raw
        .iter()
        .filter_map(|r| parse_key_path(r).ok())
        .collect();
    for depth in (1..=path.len()).rev() {
        let prefix = &path[..depth];
        if collapse.iter().any(|p| p.as_slice() == prefix) {
            return Some(true);
        }
        if expand.iter().any(|p| p.as_slice() == prefix) {
            return Some(false);
        }
    }
    None
}

/// Apply depth-limited Table Collapse and Table Expansion to `doc`, honoring **Comment Directives**.
pub(crate) fn reshape_document(
    doc: &mut DocumentMut,
    config: &Config,
    directives: &DocumentDirectives,
) {
    let rules = ReshapeRules::from_config(config);
    if rules.is_noop(directives) {
        return;
    }

    // Detach body comments belonging to empty leaf tables before collapsing neighbors
    // (toml_edit attaches comments after an empty header to the next header's prefix or doc.trailing).
    let mut body_comments = detach_empty_table_body_comments(doc);

    let mut path = Vec::new();
    let mut scope_path = Vec::new();
    collapse_children(
        doc.as_table_mut(),
        &mut path,
        &mut scope_path,
        &rules,
        config,
        directives,
        false,
        &mut body_comments,
    );

    let mut expanded_paths = Vec::new();
    expand_children(
        doc.as_table_mut(),
        &mut path,
        &mut scope_path,
        &rules,
        config,
        directives,
        true,
        &mut expanded_paths,
    );

    if !expanded_paths.is_empty() {
        let mut next_pos = 0isize;
        renumber_positions(
            doc.as_table_mut(),
            &mut path,
            &expanded_paths,
            &mut next_pos,
        );
    }

    // Re-attach any body comments left on commented-only tables that were not collapsed.
    if !body_comments.is_empty() {
        reattach_body_comments(doc, &body_comments);
    }
}

#[derive(Clone)]
struct VisibleTableRef {
    path: Vec<String>,
    is_empty_leaf: bool,
}

fn collect_visible_tables_in_order(
    table: &Table,
    path: &mut Vec<String>,
    out: &mut Vec<VisibleTableRef>,
) {
    let mut keys: Vec<(isize, String, bool)> = table
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Table(sub) if !sub.is_dotted() => {
                Some((effective_table_position(sub), k.to_owned(), false))
            }
            Item::ArrayOfTables(aot) => {
                let first_pos = aot
                    .iter()
                    .next()
                    .map(effective_table_position)
                    .unwrap_or(isize::MAX);
                Some((first_pos, k.to_owned(), true))
            }
            _ => None,
        })
        .collect();
    keys.sort_by_key(|(pos, _, _)| *pos);

    for (_, key_str, is_aot) in keys {
        path.push(key_str.clone());
        if is_aot {
            if let Some(Item::ArrayOfTables(aot)) = table.get(&key_str) {
                for elem in aot.iter() {
                    out.push(VisibleTableRef {
                        path: path.clone(),
                        is_empty_leaf: false,
                    });
                    collect_visible_tables_in_order(elem, path, out);
                }
            }
        } else if let Some(Item::Table(sub)) = table.get(&key_str) {
            let has_values = !sub.get_values().is_empty();
            let has_children = has_non_dotted_children(sub);
            let is_visible = !(sub.is_implicit() && !has_values);
            if is_visible {
                out.push(VisibleTableRef {
                    path: path.clone(),
                    is_empty_leaf: !has_values && !has_children,
                });
            }
            collect_visible_tables_in_order(sub, path, out);
        }
        path.pop();
    }
}

/// Split leading comment lines (before any blank line) from `raw`.
/// Returns `(body_comment, remainder)` if `raw` begins with a comment line.
fn split_leading_body_comment(raw: &str) -> Option<(String, String)> {
    let mut lines = raw.split_inclusive('\n').peekable();
    let mut body = String::new();
    let mut saw_comment = false;

    while let Some(line) = lines.peek().copied() {
        let trimmed = line.trim_end_matches('\n').trim_start_matches([' ', '\t']);
        if trimmed.is_empty() {
            // Blank line ends the body-comment block belonging to the preceding empty header.
            break;
        }
        if trimmed.starts_with('#') {
            saw_comment = true;
            body.push_str(line);
            lines.next();
        } else {
            break;
        }
    }

    if !saw_comment {
        return None;
    }

    let rest: String = lines.collect();
    Some((body, rest))
}

fn get_table_mut<'a>(root: &'a mut Table, path: &[String]) -> Option<&'a mut Table> {
    let mut cur = root;
    for seg in path {
        cur = match cur.get_mut(seg)? {
            Item::Table(t) => t,
            Item::ArrayOfTables(aot) => aot.iter_mut().next()?,
            _ => return None,
        };
    }
    Some(cur)
}

fn detach_empty_table_body_comments(doc: &mut DocumentMut) -> HashMap<Vec<String>, String> {
    let mut visible = Vec::new();
    let mut path = Vec::new();
    collect_visible_tables_in_order(doc.as_table(), &mut path, &mut visible);

    let mut detached = HashMap::new();
    for i in 0..visible.len() {
        if !visible[i].is_empty_leaf {
            continue;
        }
        let table_path = visible[i].path.clone();
        if i + 1 < visible.len() {
            let next_path = visible[i + 1].path.clone();
            let raw_prefix = get_table_mut(doc.as_table_mut(), &next_path)
                .and_then(|t| t.decor().prefix())
                .and_then(|r| r.as_str())
                .map(str::to_owned);
            if let Some(raw) = raw_prefix
                && let Some((body, rest)) = split_leading_body_comment(&raw)
                && let Some(next_tbl) = get_table_mut(doc.as_table_mut(), &next_path)
            {
                next_tbl.decor_mut().set_prefix(rest);
                detached.insert(table_path, body);
            }
        } else {
            let raw_trailing = doc.trailing().as_str().unwrap_or("").to_owned();
            if let Some((body, rest)) = split_leading_body_comment(&raw_trailing) {
                doc.set_trailing(rest);
                detached.insert(table_path, body);
            }
        }
    }
    detached
}

fn reattach_body_comments(doc: &mut DocumentMut, body_comments: &HashMap<Vec<String>, String>) {
    let mut visible = Vec::new();
    let mut path = Vec::new();
    collect_visible_tables_in_order(doc.as_table(), &mut path, &mut visible);

    for (i, entry) in visible.iter().enumerate() {
        let Some(body) = body_comments.get(&entry.path) else {
            continue;
        };
        if i + 1 < visible.len() {
            let next_path = &visible[i + 1].path;
            if let Some(next_tbl) = get_table_mut(doc.as_table_mut(), next_path) {
                let existing = next_tbl
                    .decor()
                    .prefix()
                    .and_then(|r| r.as_str())
                    .unwrap_or("")
                    .to_owned();
                let mut combined = body.clone();
                if !combined.ends_with('\n') {
                    combined.push('\n');
                }
                combined.push_str(&existing);
                next_tbl.decor_mut().set_prefix(combined);
            }
        } else {
            let existing = doc.trailing().as_str().unwrap_or("").to_owned();
            let mut combined = body.clone();
            if !combined.ends_with('\n') {
                combined.push('\n');
            }
            combined.push_str(&existing);
            doc.set_trailing(combined);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collapse_children(
    parent: &mut Table,
    parent_path: &mut Vec<String>,
    scope_path: &mut Vec<ScopeStep>,
    rules: &ReshapeRules,
    config: &Config,
    directives: &DocumentDirectives,
    parent_is_repeated: bool,
    body_comments: &mut HashMap<Vec<String>, String>,
) {
    let mut keys: Vec<(Option<isize>, String, bool)> = parent
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Table(sub) if !sub.is_dotted() => Some((sub.position(), k.to_owned(), false)),
            Item::ArrayOfTables(aot) => {
                let first_pos = aot.iter().next().and_then(Table::position);
                Some((first_pos, k.to_owned(), true))
            }
            _ => None,
        })
        .collect();
    keys.sort_by_key(|(pos, _, _)| pos.unwrap_or(isize::MAX));

    for (_, key_str, is_aot) in keys {
        parent_path.push(key_str.clone());
        scope_path.push(ScopeStep::Key(key_str.clone()));

        if is_aot {
            if let Some(Item::ArrayOfTables(aot)) = parent.get_mut(&key_str) {
                let repeated = aot.len() > 1;
                for (idx, elem) in aot.iter_mut().enumerate() {
                    scope_path.push(ScopeStep::Index(idx));
                    collapse_children(
                        elem,
                        parent_path,
                        scope_path,
                        rules,
                        config,
                        directives,
                        repeated,
                        body_comments,
                    );
                    scope_path.pop();
                }
            }

            let decision =
                rules.should_collapse(parent_path, scope_path, directives, &config.cli_overrides);
            let child_path = parent_path.clone();
            parent_path.pop();
            scope_path.pop();

            if parent_is_repeated || !config.collapse_arrays_of_tables || decision != Some(true) {
                continue;
            }

            collapse_array_of_tables(parent, &key_str, config, &child_path);
            continue;
        }

        // First recurse deepest-first into this child table.
        if let Some(Item::Table(sub)) = parent.get_mut(&key_str) {
            collapse_children(
                sub,
                parent_path,
                scope_path,
                rules,
                config,
                directives,
                false,
                body_comments,
            );
        }

        let child_path = parent_path.clone();
        let decision =
            rules.should_collapse(parent_path, scope_path, directives, &config.cli_overrides);
        parent_path.pop();
        scope_path.pop();

        if parent_is_repeated || decision != Some(true) {
            continue;
        }

        let display_key = parent
            .key(&key_str)
            .map(|k| k.display_repr().into_owned())
            .unwrap_or_else(|| key_str.clone());

        let Some(Item::Table(sub)) = parent.get_mut(&key_str) else {
            continue;
        };

        let has_values = !sub.get_values().is_empty();
        let has_child_tables = has_non_dotted_children(sub);
        if has_child_tables {
            // Parents that still have child tables that were not collapsed are kept as headers
            // (prevents collapsing empty parents and avoids collapse/expand oscillation).
            continue;
        }

        if !has_values && !has_child_tables {
            // Implicit tables without values shouldn't materialize as `name = {}`.
            if sub.is_implicit() {
                continue;
            }
            let body_comment = body_comments.get(&child_path).cloned();
            if body_comment.is_some() {
                if !config.collapse_commented_only_tables {
                    continue;
                }
            } else if !config.collapse_empty_tables {
                continue;
            }

            if config.skip_collapse_on_line_width
                && visual_width(&format!("{display_key} = {{}}"), config.indent_width)
                    > config.line_width
            {
                continue;
            }

            let header_comment = extract_header_comment(sub);
            let mut inline = InlineTable::new();
            inline.decor_mut().set_prefix(" ");
            parent.insert(&key_str, Item::Value(Value::InlineTable(inline)));
            body_comments.remove(&child_path);

            let mut combined = String::new();
            if let Some(hc) = header_comment {
                combined.push_str(&hc);
                if !combined.ends_with('\n') {
                    combined.push('\n');
                }
            }
            if let Some(bc) = body_comment {
                combined.push_str(&bc);
                if !combined.ends_with('\n') {
                    combined.push('\n');
                }
            }

            if let Some(mut key_mut) = parent.key_mut(&key_str) {
                key_mut.leaf_decor_mut().set_prefix(combined);
                key_mut.leaf_decor_mut().set_suffix(" ");
            }
            continue;
        }

        if config.skip_collapse_on_line_width
            && entries_exceed_line_width(sub, &display_key, config)
        {
            continue;
        }

        let (stationary_prefix, header_comment) = split_header_prefix_for_collapse(sub);
        sub.set_implicit(false);
        sub.set_dotted(true);
        sub.decor_mut().clear();

        if let Some(comment) = header_comment {
            prepend_comment_to_first_entry(sub, &comment);
        }
        if let Some(stationary) = stationary_prefix {
            prepend_prefix_to_table(parent, &stationary);
        }
    }
}

fn collapse_array_of_tables(parent: &mut Table, key_str: &str, config: &Config, _path: &[String]) {
    let Some(Item::ArrayOfTables(aot)) = parent.get(key_str) else {
        return;
    };

    let mut arr = Array::new();
    let mut first_header_comment: Option<String> = None;

    for (i, elem) in aot.iter().enumerate() {
        let hc = extract_header_comment(elem);
        let inline = table_to_inline_table(elem, config.toml_version);
        let mut val = Value::InlineTable(inline);
        if i == 0 {
            first_header_comment = hc;
        } else if let Some(comment) = hc {
            val.decor_mut().set_prefix(format!("\n{comment}"));
        }
        arr.push_formatted(val);
    }

    if config.skip_collapse_on_line_width {
        let display_key = parent
            .key(key_str)
            .map(|k| k.display_repr().into_owned())
            .unwrap_or_else(|| key_str.to_owned());
        let width = value_single_line_repr(&Value::Array(arr.clone()))
            .map(|s| {
                visual_width(&display_key, config.indent_width)
                    + 3
                    + visual_width(&s, config.indent_width)
            })
            .unwrap_or(usize::MAX);
        if width > config.line_width {
            return;
        }
    }

    let mut arr_val = Value::Array(arr);
    arr_val.decor_mut().set_prefix(" ");
    parent.insert(key_str, Item::Value(arr_val));
    if let Some(mut key_mut) = parent.key_mut(key_str) {
        let prefix = first_header_comment.unwrap_or_default();
        key_mut.leaf_decor_mut().set_prefix(prefix);
        key_mut.leaf_decor_mut().set_suffix(" ");
    }
}

fn table_to_inline_table(table: &Table, version: TomlVersion) -> InlineTable {
    let mut inline = InlineTable::new();
    for (k, item) in table.iter() {
        let val = match item {
            Item::Value(v) => {
                let mut cloned = v.clone();
                if version == TomlVersion::V1_0_0
                    && let Value::InlineTable(ref mut inner) = cloned
                {
                    inner.set_trailing_comma(false);
                    inner.set_trailing("");
                }
                cloned
            }
            Item::Table(sub) => Value::InlineTable(table_to_inline_table(sub, version)),
            Item::ArrayOfTables(aot) => {
                let mut arr = Array::new();
                for sub in aot.iter() {
                    arr.push(Value::InlineTable(table_to_inline_table(sub, version)));
                }
                Value::Array(arr)
            }
            Item::None => continue,
        };
        inline.insert(k, val);
    }
    inline.set_dotted(false);
    inline
}

fn entries_exceed_line_width(table: &Table, prefix: &str, config: &Config) -> bool {
    for (k, item) in table.iter() {
        let key_repr = table
            .key(k)
            .map(|kk| kk.display_repr().into_owned())
            .unwrap_or_else(|| k.to_owned());
        let full_key = format!("{prefix}.{key_repr}");
        match item {
            Item::Table(sub) if sub.is_dotted() => {
                if entries_exceed_line_width(sub, &full_key, config) {
                    return true;
                }
            }
            Item::Value(val) => {
                let rendered = value_single_line_repr(val).unwrap_or_else(|| {
                    let s = strip_decor_from_rendered_value(val);
                    s.lines().next().unwrap_or("").to_owned()
                });
                let line_width = visual_width(&full_key, config.indent_width)
                    + 3
                    + visual_width(&rendered, config.indent_width);
                if line_width > config.line_width {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

fn has_non_dotted_children(table: &Table) -> bool {
    table.iter().any(|(_, item)| match item {
        Item::Table(sub) => !sub.is_dotted(),
        Item::ArrayOfTables(_) => true,
        _ => false,
    })
}

/// Extract comment lines directly above a table header, dropping leading blank lines.
fn extract_header_comment(table: &Table) -> Option<String> {
    let prefix = table.decor().prefix()?.as_str()?;
    let trimmed = prefix.trim_start_matches('\n');
    if trimmed.is_empty() || !trimmed.contains('#') {
        return None;
    }
    Some(trimmed.to_owned())
}

/// Separate any leading `#:toml-fmt` document directive block (including blank lines between
/// it and the header) from the header's own attached comments so collapsing a table never
/// drags a document directive inside its ancestor table header.
fn split_header_prefix_for_collapse(table: &Table) -> (Option<String>, Option<String>) {
    let Some(prefix) = table.decor().prefix().and_then(|r| r.as_str()) else {
        return (None, None);
    };
    let trimmed = prefix.trim_start_matches('\n');
    if trimmed.is_empty() || !trimmed.contains('#') {
        return (None, None);
    }
    let lines: Vec<&str> = trimmed.split_inclusive('\n').collect();
    let last_doc_idx = lines
        .iter()
        .rposition(|line| crate::directives::is_doc_directive_line(line.trim_start()));
    let Some(idx) = last_doc_idx else {
        return (None, Some(trimmed.to_owned()));
    };
    let mut split_at = idx + 1;
    while split_at < lines.len() && lines[split_at].trim().is_empty() {
        split_at += 1;
    }
    let stationary = lines[..split_at].concat();
    let attached: String = lines[split_at..].concat();
    let attached = if attached.contains('#') {
        Some(attached)
    } else {
        None
    };
    (Some(stationary), attached)
}

fn prepend_prefix_to_table(table: &mut Table, prefix: &str) {
    let existing = table
        .decor()
        .prefix()
        .and_then(|r| r.as_str())
        .unwrap_or("")
        .to_owned();
    let mut combined = prefix.to_owned();
    if !combined.ends_with('\n') {
        combined.push('\n');
    }
    combined.push_str(&existing);
    table.decor_mut().set_prefix(combined);
}

/// Prepend `comment` (ending with `\n`) onto the first key-value entry of `table`.
fn prepend_comment_to_first_entry(table: &mut Table, comment: &str) {
    let Some(first_key) = table.iter().find_map(|(k, item)| match item {
        Item::Value(_) => Some(k.to_owned()),
        Item::Table(sub) if sub.is_dotted() => Some(k.to_owned()),
        _ => None,
    }) else {
        return;
    };

    match table.get_mut(&first_key) {
        Some(Item::Table(sub)) if sub.is_dotted() => {
            prepend_comment_to_first_entry(sub, comment);
        }
        Some(Item::Value(_)) => {
            if let Some(mut key) = table.key_mut(&first_key) {
                let existing = key
                    .leaf_decor()
                    .prefix()
                    .and_then(|r| r.as_str())
                    .unwrap_or("")
                    .to_owned();
                let mut combined = String::with_capacity(comment.len() + existing.len());
                combined.push_str(comment);
                if !combined.ends_with('\n') {
                    combined.push('\n');
                }
                combined.push_str(existing.trim_start_matches('\n'));
                key.leaf_decor_mut().set_prefix(combined);
            }
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn expand_children(
    table: &mut Table,
    table_path: &mut Vec<String>,
    scope_path: &mut Vec<ScopeStep>,
    rules: &ReshapeRules,
    config: &Config,
    directives: &DocumentDirectives,
    is_root: bool,
    expanded_paths: &mut Vec<Vec<String>>,
) {
    let existing_keys: Vec<(String, bool)> = table
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Table(sub) => Some((k.to_owned(), sub.is_dotted())),
            Item::ArrayOfTables(_) => Some((k.to_owned(), false)),
            _ => None,
        })
        .collect();

    let mut newly_expanded: Vec<String> = Vec::new();

    for (key_str, is_dotted) in existing_keys {
        if !is_dotted {
            table_path.push(key_str.clone());
            scope_path.push(ScopeStep::Key(key_str.clone()));
            match table.get_mut(&key_str) {
                Some(Item::Table(sub)) => {
                    expand_children(
                        sub,
                        table_path,
                        scope_path,
                        rules,
                        config,
                        directives,
                        false,
                        expanded_paths,
                    );
                }
                Some(Item::ArrayOfTables(aot)) => {
                    for (idx, elem) in aot.iter_mut().enumerate() {
                        scope_path.push(ScopeStep::Index(idx));
                        expand_children(
                            elem,
                            table_path,
                            scope_path,
                            rules,
                            config,
                            directives,
                            false,
                            expanded_paths,
                        );
                        scope_path.pop();
                    }
                }
                _ => {}
            }
            table_path.pop();
            scope_path.pop();
            continue;
        }

        table_path.push(key_str.clone());
        scope_path.push(ScopeStep::Key(key_str.clone()));
        let decision =
            rules.should_collapse(table_path, scope_path, directives, &config.cli_overrides);
        if decision == Some(false) {
            if let Some(Item::Table(sub)) = table.get_mut(&key_str) {
                let comment = take_first_entry_comment(sub);
                sub.set_dotted(false);
                sub.set_implicit(false);
                if let Some(c) = comment {
                    sub.decor_mut().set_prefix(c);
                }
                expanded_paths.push(table_path.clone());
                expand_children(
                    sub,
                    table_path,
                    scope_path,
                    rules,
                    config,
                    directives,
                    false,
                    expanded_paths,
                );
                newly_expanded.push(key_str.clone());
            }
        } else if rules.has_expand_descendant(table_path, directives, &config.cli_overrides)
            && let Some(Item::Table(sub)) = table.get_mut(&key_str)
        {
            // A descendant overrides this dotted parent with expand_tables:
            // promote the intermediate parent to non-dotted implicit so `[a.b]` can emit.
            let before = expanded_paths.len();
            expand_children(
                sub,
                table_path,
                scope_path,
                rules,
                config,
                directives,
                false,
                expanded_paths,
            );
            if expanded_paths.len() > before {
                sub.set_dotted(false);
                sub.set_implicit(!has_direct_entries(sub));
                expanded_paths.push(table_path.clone());
                newly_expanded.push(key_str.clone());
            }
        }
        table_path.pop();
        scope_path.pop();
    }

    if !newly_expanded.is_empty()
        && !is_root
        && !has_direct_entries(table)
        && has_non_dotted_children(table)
    {
        let parent_comment = extract_header_comment(table);
        table.set_implicit(true);
        table.decor_mut().clear();
        if let Some(comment) = parent_comment
            && let Some(first_key) = newly_expanded.first()
            && let Some(Item::Table(first_sub)) = table.get_mut(first_key)
        {
            let existing = first_sub
                .decor()
                .prefix()
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .to_owned();
            let mut combined = comment;
            if !combined.ends_with('\n') {
                combined.push('\n');
            }
            combined.push_str(existing.trim_start_matches('\n'));
            first_sub.decor_mut().set_prefix(combined);
        }
    }
}

/// Assign global monotonic `Table::position()` values in depth-first emit order,
/// placing newly expanded children immediately after their parent's direct entries
/// and before any pre-existing sibling tables.
fn renumber_positions(
    table: &mut Table,
    table_path: &mut Vec<String>,
    expanded_paths: &[Vec<String>],
    next_pos: &mut isize,
) {
    let mut expanded_here: Vec<String> = Vec::new();
    let mut existing_here: Vec<(Option<isize>, String, bool)> = Vec::new();

    for (k, item) in table.iter() {
        match item {
            Item::Table(sub) if !sub.is_dotted() => {
                table_path.push(k.to_owned());
                let is_new = expanded_paths.iter().any(|p| p == table_path);
                table_path.pop();
                if is_new {
                    expanded_here.push(k.to_owned());
                } else {
                    existing_here.push((sub.position(), k.to_owned(), false));
                }
            }
            Item::ArrayOfTables(aot) => {
                let first_pos = aot.iter().next().and_then(Table::position);
                existing_here.push((first_pos, k.to_owned(), true));
            }
            _ => {}
        }
    }

    existing_here.sort_by_key(|(pos, _, _)| pos.unwrap_or(isize::MAX));

    for key_str in expanded_here {
        table_path.push(key_str.clone());
        if let Some(Item::Table(sub)) = table.get_mut(&key_str) {
            sub.set_position(Some(*next_pos));
            *next_pos += 1;
            renumber_positions(sub, table_path, expanded_paths, next_pos);
        }
        table_path.pop();
    }

    for (_, key_str, is_aot) in existing_here {
        table_path.push(key_str.clone());
        if is_aot {
            if let Some(Item::ArrayOfTables(aot)) = table.get_mut(&key_str) {
                for elem in aot.iter_mut() {
                    elem.set_position(Some(*next_pos));
                    *next_pos += 1;
                    renumber_positions(elem, table_path, expanded_paths, next_pos);
                }
            }
        } else if let Some(Item::Table(sub)) = table.get_mut(&key_str) {
            sub.set_position(Some(*next_pos));
            *next_pos += 1;
            renumber_positions(sub, table_path, expanded_paths, next_pos);
        }
        table_path.pop();
    }
}

fn has_direct_entries(table: &Table) -> bool {
    table.iter().any(|(_, item)| match item {
        Item::Value(_) => true,
        Item::Table(sub) => sub.is_dotted(),
        _ => false,
    })
}

fn take_first_entry_comment(table: &mut Table) -> Option<String> {
    let first_key = table.iter().find_map(|(k, item)| match item {
        Item::Value(_) => Some(k.to_owned()),
        Item::Table(sub) if sub.is_dotted() => Some(k.to_owned()),
        _ => None,
    })?;

    match table.get_mut(&first_key) {
        Some(Item::Table(sub)) if sub.is_dotted() => take_first_entry_comment(sub),
        Some(Item::Value(_)) => {
            let mut key = table.key_mut(&first_key)?;
            let raw = key.leaf_decor().prefix()?.as_str()?.to_owned();
            let trimmed = raw.trim_start_matches('\n');
            if trimmed.is_empty() || !trimmed.contains('#') {
                return None;
            }
            let comment = trimmed.to_owned();
            key.leaf_decor_mut().set_prefix("");
            Some(comment)
        }
        _ => None,
    }
}
