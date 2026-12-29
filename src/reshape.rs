use std::collections::HashMap;

use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, Value};

use crate::config::{Config, PartialConfig, TomlVersion, parse_key_path};
use crate::directives::{DocumentDirectives, FormatterOption, ScopeStep};
use crate::format::{
    collect_child_table_order, prepend_decor_prefix, strip_decor_from_rendered_value,
    value_single_line_repr, visual_width,
};

struct ReshapeTableRule {
    segments: Vec<String>,
    collapse: bool,
    rank: u32,
}

pub(crate) struct ReshapeRules {
    expand_table_depth: Option<usize>,
    collapse_table_depth: Option<usize>,
    table_rules: Vec<ReshapeTableRule>,
}

impl ReshapeRules {
    fn from_config(config: &Config) -> Self {
        let table_rules = if !config.reshape_table_ranks.is_empty() {
            config
                .reshape_table_ranks
                .iter()
                .filter_map(|entry| {
                    parse_key_path(&entry.path)
                        .ok()
                        .map(|segments| ReshapeTableRule {
                            segments,
                            collapse: entry.collapse,
                            rank: entry.rank,
                        })
                })
                .collect()
        } else {
            let mut rules = Vec::new();
            for raw in &config.expand.tables {
                if let Ok(segments) = parse_key_path(raw) {
                    rules.push(ReshapeTableRule {
                        segments,
                        collapse: false,
                        rank: 0,
                    });
                }
            }
            for raw in &config.collapse.tables {
                if let Ok(segments) = parse_key_path(raw) {
                    rules.push(ReshapeTableRule {
                        segments,
                        collapse: true,
                        rank: 0,
                    });
                }
            }
            rules
        };
        Self {
            expand_table_depth: config.expand.table_depth,
            collapse_table_depth: config.collapse.table_depth,
            table_rules,
        }
    }

    fn is_noop(&self, directives: &DocumentDirectives) -> bool {
        let any_directive_reshape = directives.doc.expand_table_depth.is_some()
            || directives.doc.collapse_table_depth.is_some()
            || directives.doc.expand_tables.is_some()
            || directives.doc.collapse_tables.is_some()
            || directives.tables.values().any(|d| {
                d.expand_table_depth.is_some()
                    || d.collapse_table_depth.is_some()
                    || d.expand_tables.is_some()
                    || d.collapse_tables.is_some()
            })
            || directives.entries.values().any(|d| {
                d.expand_table_depth.is_some()
                    || d.collapse_table_depth.is_some()
                    || d.expand_tables.is_some()
                    || d.collapse_tables.is_some()
            });
        self.expand_table_depth.is_none()
            && self.collapse_table_depth.is_none()
            && self.table_rules.is_empty()
            && !any_directive_reshape
    }

    /// Return `Some(true)` to collapse, `Some(false)` to expand, or `None` to leave unchanged.
    ///
    /// Precedence:
    /// 1. Explicit CLI flags (`cli.collapse_tables` / `cli.expand_tables`, then CLI depths)
    /// 2. Inline **Comment Directives** scoped to `scope_path` (or ancestors)
    /// 3. Document-level config (`collapse.tables` / `expand.tables` with provenance ranks, then depths)
    ///
    /// Within each layer, deepest matching ancestor wins; on exact same-path ties in config,
    /// later matching override / higher layer wins; within one block, `collapse.tables` wins ties.
    fn should_collapse(
        &self,
        path: &[String],
        scope_path: &[ScopeStep],
        directives: &DocumentDirectives,
        cli: &PartialConfig,
    ) -> Option<bool> {
        let dir = directives.effective_table_directive(scope_path);
        let collapse_ok =
            !directives.subtree_disables_option(scope_path, FormatterOption::CollapseTables);
        let expand_ok =
            !directives.subtree_disables_option(scope_path, FormatterOption::ExpandTables);
        let expand_depth_ok =
            !directives.subtree_disables_option(scope_path, FormatterOption::ExpandTableDepth);
        let collapse_depth_ok =
            !directives.subtree_disables_option(scope_path, FormatterOption::CollapseTableDepth);

        // 1. CLI layer: explicit expand/collapse lists (nearest ancestor, collapse wins ties),
        // then explicit --collapse-table-depth / --expand-table-depth.
        let cli_collapse = if collapse_ok {
            cli.collapse_tables.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        let cli_expand = if expand_ok {
            cli.expand_tables.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        if let Some(decision) = match_list_only(path, cli_collapse, cli_expand) {
            return Some(decision);
        }
        if collapse_depth_ok
            && let Some(target) = cli.collapse_table_depth
            && path.len() > target
        {
            return Some(true);
        }
        if expand_depth_ok
            && let Some(target) = cli.expand_table_depth
            && path.len() <= target
        {
            return Some(false);
        }

        // 2. Directive layer: nearest ancestor wins, collapse wins same-depth ties.
        let dir_collapse = if collapse_ok {
            dir.collapse_tables.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        let dir_expand = if expand_ok {
            dir.expand_tables.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        if let Some(decision) = match_list_only(path, dir_collapse, dir_expand) {
            return Some(decision);
        }

        let eff_collapse = if collapse_depth_ok {
            cli.collapse_table_depth
                .or(dir.collapse_table_depth)
                .or(self.collapse_table_depth)
        } else {
            None
        };
        let eff_expand = if expand_depth_ok {
            cli.expand_table_depth
                .or(dir.expand_table_depth)
                .or(self.expand_table_depth)
        } else {
            None
        };

        if (collapse_depth_ok && dir.collapse_table_depth.is_some())
            || (expand_depth_ok && dir.expand_table_depth.is_some())
        {
            return eval_depth_pair(path.len(), eff_expand, eff_collapse);
        }

        // 3. Config layer: deepest ancestor wins, then highest provenance rank, then collapse.
        let mut best: Option<(usize, u32, bool)> = None;
        for rule in &self.table_rules {
            if (rule.collapse && !collapse_ok) || (!rule.collapse && !expand_ok) {
                continue;
            }
            let depth = rule.segments.len();
            if depth == 0 || depth > path.len() || path[..depth] != rule.segments[..] {
                continue;
            }
            let candidate = (depth, rule.rank, rule.collapse);
            if best.is_none_or(|b| candidate > b) {
                best = Some(candidate);
            }
        }
        if let Some((_, _, collapse)) = best {
            return Some(collapse);
        }

        eval_depth_pair(path.len(), eff_expand, eff_collapse)
    }

    /// Return true if any active `expand.tables` entry is a strict descendant of `path`.
    fn has_expand_descendant(
        &self,
        path: &[String],
        scope_path: &[ScopeStep],
        directives: &DocumentDirectives,
        cli: &PartialConfig,
    ) -> bool {
        if directives.subtree_disables_option(scope_path, FormatterOption::ExpandTables) {
            return false;
        }
        if let Some(ref list) = cli.expand_tables
            && list
                .iter()
                .filter_map(|r| parse_key_path(r).ok())
                .any(|p| p.len() > path.len() && p[..path.len()] == *path)
        {
            return true;
        }
        if self
            .table_rules
            .iter()
            .filter(|r| !r.collapse)
            .any(|r| r.segments.len() > path.len() && r.segments[..path.len()] == *path)
        {
            return true;
        }
        if cli.expand_tables.is_none()
            && cli.collapse_table_depth.is_none()
            && cli.expand_table_depth.is_none()
        {
            if let Some(ref list) = directives.doc.expand_tables
                && list
                    .iter()
                    .filter_map(|r| parse_key_path(r).ok())
                    .any(|p| p.len() > path.len() && p[..path.len()] == *path)
            {
                return true;
            }
            for (dir_path, dir) in directives.tables.iter().chain(directives.entries.iter()) {
                if directives.option_disabled(dir_path, FormatterOption::ExpandTables) {
                    continue;
                }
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

    /// Return true when `expand.tables` (not merely `expand.table_depth`) selects `path`.
    fn matched_by_expand_tables(
        &self,
        path: &[String],
        scope_path: &[ScopeStep],
        directives: &DocumentDirectives,
        cli: &PartialConfig,
    ) -> bool {
        self.list_decision(path, scope_path, directives, cli) == Some(false)
    }

    fn list_decision(
        &self,
        path: &[String],
        scope_path: &[ScopeStep],
        directives: &DocumentDirectives,
        cli: &PartialConfig,
    ) -> Option<bool> {
        let dir = directives.effective_table_directive(scope_path);
        let collapse_ok =
            !directives.subtree_disables_option(scope_path, FormatterOption::CollapseTables);
        let expand_ok =
            !directives.subtree_disables_option(scope_path, FormatterOption::ExpandTables);

        let cli_collapse = if collapse_ok {
            cli.collapse_tables.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        let cli_expand = if expand_ok {
            cli.expand_tables.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        if let Some(decision) = match_list_only(path, cli_collapse, cli_expand) {
            return Some(decision);
        }

        let dir_collapse = if collapse_ok {
            dir.collapse_tables.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        let dir_expand = if expand_ok {
            dir.expand_tables.as_deref().unwrap_or(&[])
        } else {
            &[]
        };
        if let Some(decision) = match_list_only(path, dir_collapse, dir_expand) {
            return Some(decision);
        }

        let mut best: Option<(usize, u32, bool)> = None;
        for rule in &self.table_rules {
            if (rule.collapse && !collapse_ok) || (!rule.collapse && !expand_ok) {
                continue;
            }
            let depth = rule.segments.len();
            if depth == 0 || depth > path.len() || path[..depth] != rule.segments[..] {
                continue;
            }
            let candidate = (depth, rule.rank, rule.collapse);
            if best.is_none_or(|b| candidate > b) {
                best = Some(candidate);
            }
        }
        best.map(|(_, _, collapse)| collapse)
    }
}

fn eval_depth_pair(
    depth: usize,
    expand_depth: Option<usize>,
    collapse_depth: Option<usize>,
) -> Option<bool> {
    if let Some(c) = collapse_depth
        && depth > c
    {
        return Some(true);
    }
    if let Some(e) = expand_depth
        && depth <= e
    {
        return Some(false);
    }
    None
}

fn match_list_only(
    path: &[String],
    collapse_raw: &[String],
    expand_raw: &[String],
) -> Option<bool> {
    if collapse_raw.is_empty() && expand_raw.is_empty() {
        return None;
    }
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
    let mut body_comments = detach_empty_table_body_comments(doc, directives);

    let mut path = Vec::new();
    let mut display_path = Vec::new();
    let mut scope_path = Vec::new();
    collapse_children(
        doc.as_table_mut(),
        &mut path,
        &mut display_path,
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
        reattach_body_comments(doc, &body_comments, directives);
    }
}

#[derive(Clone)]
struct VisibleTableRef {
    path: Vec<String>,
    scope_path: Vec<ScopeStep>,
    is_empty_leaf: bool,
}

fn collect_visible_tables_in_order(
    table: &Table,
    path: &mut Vec<String>,
    scope_path: &mut Vec<ScopeStep>,
    out: &mut Vec<VisibleTableRef>,
) {
    let keys = collect_child_table_order(table, false);

    for (_, key_str, is_aot) in keys {
        path.push(key_str.clone());
        scope_path.push(ScopeStep::Key(key_str.clone()));
        if is_aot {
            if let Some(Item::ArrayOfTables(aot)) = table.get(&key_str) {
                for (idx, elem) in aot.iter().enumerate() {
                    scope_path.push(ScopeStep::Index(idx));
                    out.push(VisibleTableRef {
                        path: path.clone(),
                        scope_path: scope_path.clone(),
                        is_empty_leaf: false,
                    });
                    collect_visible_tables_in_order(elem, path, scope_path, out);
                    scope_path.pop();
                }
            }
        } else if let Some(Item::Table(sub)) = table.get(&key_str) {
            let has_values = !sub.get_values().is_empty();
            let has_children = has_non_dotted_children(sub);
            let is_visible = !(sub.is_implicit() && !has_values);
            if is_visible {
                out.push(VisibleTableRef {
                    path: path.clone(),
                    scope_path: scope_path.clone(),
                    is_empty_leaf: !has_values && !has_children,
                });
            }
            collect_visible_tables_in_order(sub, path, scope_path, out);
        }
        scope_path.pop();
        path.pop();
    }
}

fn visible_tables(doc: &DocumentMut) -> Vec<VisibleTableRef> {
    let mut visible = Vec::new();
    let mut path = Vec::new();
    let mut scope_path = Vec::new();
    collect_visible_tables_in_order(doc.as_table(), &mut path, &mut scope_path, &mut visible);
    visible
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

fn detach_empty_table_body_comments(
    doc: &mut DocumentMut,
    directives: &DocumentDirectives,
) -> HashMap<Vec<String>, String> {
    let visible = visible_tables(doc);

    let mut detached = HashMap::new();
    for i in 0..visible.len() {
        if !visible[i].is_empty_leaf || directives.is_all_disabled(&visible[i].scope_path) {
            continue;
        }
        let table_path = visible[i].path.clone();
        if i + 1 < visible.len() {
            if directives.is_all_disabled(&visible[i + 1].scope_path) {
                continue;
            }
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

fn reattach_body_comments(
    doc: &mut DocumentMut,
    body_comments: &HashMap<Vec<String>, String>,
    directives: &DocumentDirectives,
) {
    let visible = visible_tables(doc);

    for (i, entry) in visible.iter().enumerate() {
        let Some(body) = body_comments.get(&entry.path) else {
            continue;
        };
        if directives.is_all_disabled(&entry.scope_path) {
            continue;
        }
        if i + 1 < visible.len() {
            if directives.is_all_disabled(&visible[i + 1].scope_path) {
                continue;
            }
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

/// Compute the full dotted key prefix relative to the target ancestor table header
/// that will own `display_path` after collapsing ancestor tables.
fn collapsed_key_prefix(
    path: &[String],
    display_path: &[String],
    scope_path: &[ScopeStep],
    rules: &ReshapeRules,
    config: &Config,
    directives: &DocumentDirectives,
) -> String {
    let mut cur_path_len = path.len().saturating_sub(1);
    let mut cur_scope_len = scope_path.len().saturating_sub(1);

    while cur_path_len > 0 && cur_scope_len > 0 {
        if matches!(scope_path[cur_scope_len - 1], ScopeStep::Index(_)) {
            break;
        }
        if rules.should_collapse(
            &path[..cur_path_len],
            &scope_path[..cur_scope_len],
            directives,
            &config.cli_overrides,
        ) != Some(true)
        {
            break;
        }
        cur_path_len -= 1;
        cur_scope_len -= 1;
    }

    display_path[cur_path_len..].join(".")
}

#[allow(clippy::too_many_arguments)]
fn collapse_children(
    parent: &mut Table,
    parent_path: &mut Vec<String>,
    display_path: &mut Vec<String>,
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
        let display_key = parent
            .key(&key_str)
            .map(|k| k.display_repr().into_owned())
            .unwrap_or_else(|| key_str.clone());
        parent_path.push(key_str.clone());
        display_path.push(display_key);
        scope_path.push(ScopeStep::Key(key_str.clone()));

        if directives.is_all_disabled(scope_path) {
            parent_path.pop();
            display_path.pop();
            scope_path.pop();
            continue;
        }

        if is_aot {
            if let Some(Item::ArrayOfTables(aot)) = parent.get_mut(&key_str) {
                let repeated = aot.len() > 1;
                for (idx, elem) in aot.iter_mut().enumerate() {
                    scope_path.push(ScopeStep::Index(idx));
                    if !directives.is_all_disabled(scope_path) {
                        collapse_children(
                            elem,
                            parent_path,
                            display_path,
                            scope_path,
                            rules,
                            config,
                            directives,
                            repeated,
                            body_comments,
                        );
                    }
                    scope_path.pop();
                }
            }

            let (decision, collapsed_prefix) = pop_eval_collapse(
                parent_path,
                display_path,
                scope_path,
                rules,
                config,
                directives,
            );

            let dir = directives.effective_table_directive(scope_path);
            let cli = &config.cli_overrides;
            let eff_collapse_aot = cli
                .collapse_arrays_of_tables
                .or(dir.collapse_arrays_of_tables)
                .unwrap_or(config.collapse.arrays_of_tables);
            if parent_is_repeated
                || !eff_collapse_aot
                || directives
                    .subtree_disables_option(scope_path, FormatterOption::CollapseArraysOfTables)
                || decision != Some(true)
            {
                continue;
            }

            let eff_skip_len = cli
                .collapse_skip_on_max_line_length
                .or(dir.collapse_skip_on_max_line_length)
                .unwrap_or(config.collapse.skip_on_max_line_length);
            let skip_line_width = eff_skip_len
                && config.max_line_length.as_limit().is_some()
                && !directives.subtree_disables_option(
                    scope_path,
                    FormatterOption::SkipCollapseOnMaxLineLength,
                )
                && !directives.subtree_disables_option(scope_path, FormatterOption::MaxLineLength);
            collapse_array_of_tables(parent, &key_str, config, &collapsed_prefix, skip_line_width);
            continue;
        }

        // First recurse deepest-first into this child table.
        if let Some(Item::Table(sub)) = parent.get_mut(&key_str) {
            collapse_children(
                sub,
                parent_path,
                display_path,
                scope_path,
                rules,
                config,
                directives,
                false,
                body_comments,
            );
        }

        let child_path = parent_path.clone();
        let (decision, collapsed_prefix) = pop_eval_collapse(
            parent_path,
            display_path,
            scope_path,
            rules,
            config,
            directives,
        );

        if parent_is_repeated || decision != Some(true) {
            continue;
        }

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
            let dir = directives.effective_table_directive(scope_path);
            let cli = &config.cli_overrides;
            let body_comment = body_comments.get(&child_path).cloned();
            if body_comment.is_some() {
                let eff_commented = cli
                    .collapse_commented_only_tables
                    .or(dir.collapse_commented_only_tables)
                    .unwrap_or(config.collapse.commented_only_tables);
                if !eff_commented
                    || directives
                        .option_disabled(scope_path, FormatterOption::CollapseCommentedOnlyTables)
                {
                    continue;
                }
            } else {
                let eff_empty = cli
                    .collapse_empty_tables
                    .or(dir.collapse_empty_tables)
                    .unwrap_or(config.collapse.empty_tables);
                if !eff_empty
                    || directives.option_disabled(scope_path, FormatterOption::CollapseEmptyTables)
                {
                    continue;
                }
            }

            let eff_skip_len = cli
                .collapse_skip_on_max_line_length
                .or(dir.collapse_skip_on_max_line_length)
                .unwrap_or(config.collapse.skip_on_max_line_length);
            let skip_line_width = eff_skip_len
                && config.max_line_length.as_limit().is_some()
                && !directives.subtree_disables_option(
                    scope_path,
                    FormatterOption::SkipCollapseOnMaxLineLength,
                )
                && !directives.subtree_disables_option(scope_path, FormatterOption::MaxLineLength);
            if skip_line_width
                && let Some(limit) = config.max_line_length.as_limit()
                && visual_width(&format!("{collapsed_prefix} = {{}}"), config.tab_width) > limit
            {
                continue;
            }

            let (stationary_prefix, header_comment) = split_header_prefix_for_collapse(sub);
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
            if let Some(stationary) = stationary_prefix {
                prepend_prefix_to_table(parent, &stationary);
            }
            continue;
        }

        let dir = directives.effective_table_directive(scope_path);
        let eff_skip_len = config
            .cli_overrides
            .collapse_skip_on_max_line_length
            .or(dir.collapse_skip_on_max_line_length)
            .unwrap_or(config.collapse.skip_on_max_line_length);
        let skip_line_width = eff_skip_len
            && config.max_line_length.as_limit().is_some()
            && !directives
                .subtree_disables_option(scope_path, FormatterOption::SkipCollapseOnMaxLineLength)
            && !directives.subtree_disables_option(scope_path, FormatterOption::MaxLineLength);
        if skip_line_width && entries_exceed_line_width(sub, &collapsed_prefix, config) {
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

fn collapse_array_of_tables(
    parent: &mut Table,
    key_str: &str,
    config: &Config,
    collapsed_prefix: &str,
    skip_line_width: bool,
) {
    let Some(Item::ArrayOfTables(aot)) = parent.get(key_str) else {
        return;
    };

    let mut arr = Array::new();
    let mut first_stationary_prefix: Option<String> = None;
    let mut first_header_comment: Option<String> = None;

    for (i, elem) in aot.iter().enumerate() {
        let (stationary, hc) = if i == 0 {
            split_header_prefix_for_collapse(elem)
        } else {
            (None, extract_header_comment(elem))
        };
        let inline = table_to_inline_table(elem, config.toml_version);
        let mut val = Value::InlineTable(inline);
        if i == 0 {
            first_stationary_prefix = stationary;
            first_header_comment = hc;
        } else if let Some(comment) = hc {
            val.decor_mut().set_prefix(format!("\n{comment}"));
        }
        arr.push_formatted(val);
    }

    if skip_line_width && let Some(limit) = config.max_line_length.as_limit() {
        let width = value_single_line_repr(&Value::Array(arr.clone()))
            .map(|s| {
                visual_width(collapsed_prefix, config.tab_width)
                    + 3
                    + visual_width(&s, config.tab_width)
            })
            .unwrap_or(usize::MAX);
        if width > limit {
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
    if let Some(stationary) = first_stationary_prefix {
        prepend_prefix_to_table(parent, &stationary);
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
    let Some(limit) = config.max_line_length.as_limit() else {
        return false;
    };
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
                let line_width = visual_width(&full_key, config.tab_width)
                    + 3
                    + visual_width(&rendered, config.tab_width);
                if line_width > limit {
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

/// Separate any leading `#:` header comments (such as `#:schema`) or document-level
/// `# toml-fmt:` directive block (including blank lines between it and the header) from
/// the header's own attached comments so collapsing a table never drags them inside its
/// ancestor table header.
fn split_header_prefix_for_collapse(table: &Table) -> (Option<String>, Option<String>) {
    let Some(prefix) = table.decor().prefix().and_then(|r| r.as_str()) else {
        return (None, None);
    };
    let trimmed = prefix.trim_start_matches('\n');
    if trimmed.is_empty() || !trimmed.contains('#') {
        return (None, None);
    }
    let Some((stationary, attached)) = crate::directives::split_stationary_header_prefix(trimmed)
    else {
        return (None, Some(trimmed.to_owned()));
    };
    let attached = if attached.contains('#') {
        Some(attached)
    } else {
        None
    };
    (Some(stationary), attached)
}

fn pop_eval_collapse(
    parent_path: &mut Vec<String>,
    display_path: &mut Vec<String>,
    scope_path: &mut Vec<ScopeStep>,
    rules: &ReshapeRules,
    config: &Config,
    directives: &DocumentDirectives,
) -> (Option<bool>, String) {
    let decision =
        rules.should_collapse(parent_path, scope_path, directives, &config.cli_overrides);
    let collapsed_prefix = collapsed_key_prefix(
        parent_path,
        display_path,
        scope_path,
        rules,
        config,
        directives,
    );
    parent_path.pop();
    display_path.pop();
    scope_path.pop();
    (decision, collapsed_prefix)
}

fn prepend_prefix_to_table(table: &mut Table, prefix: &str) {
    prepend_decor_prefix(table.decor_mut(), prefix);
}

fn first_direct_entry_key(table: &Table) -> Option<String> {
    table.iter().find_map(|(k, item)| match item {
        Item::Value(_) => Some(k.to_owned()),
        Item::Table(sub) if sub.is_dotted() => Some(k.to_owned()),
        _ => None,
    })
}

/// Prepend `comment` (ending with `\n`) onto the first key-value entry of `table`.
fn prepend_comment_to_first_entry(table: &mut Table, comment: &str) {
    let Some(first_key) = first_direct_entry_key(table) else {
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
        table_path.push(key_str.clone());
        scope_path.push(ScopeStep::Key(key_str.clone()));
        if directives.is_all_disabled(scope_path) {
            table_path.pop();
            scope_path.pop();
            continue;
        }
        if !is_dotted {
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
                        if !directives.is_all_disabled(scope_path) {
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
                        }
                        scope_path.pop();
                    }
                }
                _ => {}
            }
            table_path.pop();
            scope_path.pop();
            continue;
        }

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
        } else if rules.has_expand_descendant(
            table_path,
            scope_path,
            directives,
            &config.cli_overrides,
        ) && let Some(Item::Table(sub)) = table.get_mut(&key_str)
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

    let inline_keys: Vec<String> = table
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Value(Value::InlineTable(_)) => Some(k.to_owned()),
            _ => None,
        })
        .collect();
    for key_str in inline_keys {
        table_path.push(key_str.clone());
        scope_path.push(ScopeStep::Key(key_str.clone()));
        if !directives.is_all_disabled(scope_path)
            && expand_inline_table_at(
                table,
                &key_str,
                table_path,
                scope_path,
                rules,
                config,
                directives,
                true,
                expanded_paths,
            )
        {
            newly_expanded.push(key_str);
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

    fn assign_table_pos(
        sub: &mut Table,
        table_path: &mut Vec<String>,
        expanded_paths: &[Vec<String>],
        next_pos: &mut isize,
    ) {
        sub.set_position(Some(*next_pos));
        *next_pos += 1;
        renumber_positions(sub, table_path, expanded_paths, next_pos);
    }

    for key_str in expanded_here {
        table_path.push(key_str.clone());
        if let Some(Item::Table(sub)) = table.get_mut(&key_str) {
            assign_table_pos(sub, table_path, expanded_paths, next_pos);
        }
        table_path.pop();
    }

    for (_, key_str, is_aot) in existing_here {
        table_path.push(key_str.clone());
        if is_aot {
            if let Some(Item::ArrayOfTables(aot)) = table.get_mut(&key_str) {
                for elem in aot.iter_mut() {
                    assign_table_pos(elem, table_path, expanded_paths, next_pos);
                }
            }
        } else if let Some(Item::Table(sub)) = table.get_mut(&key_str) {
            assign_table_pos(sub, table_path, expanded_paths, next_pos);
        }
        table_path.pop();
    }
}

fn resolve_expand_flag(
    scope_path: &[ScopeStep],
    directives: &DocumentDirectives,
    opt: FormatterOption,
    cli: Option<bool>,
    configured: bool,
    disabled_value: bool,
) -> bool {
    if directives.option_disabled(scope_path, opt) {
        disabled_value
    } else {
        cli.unwrap_or(configured)
    }
}

fn resolve_inline_tables(
    scope_path: &[ScopeStep],
    config: &Config,
    directives: &DocumentDirectives,
) -> bool {
    if directives.option_disabled(scope_path, FormatterOption::ExpandInlineTables) {
        return false;
    }
    if let Some(v) = config.cli_overrides.expand_inline_tables {
        return v;
    }
    directives
        .effective_entry_directive(scope_path)
        .expand_inline_tables
        .unwrap_or(config.expand.inline_tables)
}

#[allow(clippy::too_many_arguments)]
fn expand_inline_table_at(
    parent: &mut Table,
    key_str: &str,
    table_path: &[String],
    scope_path: &[ScopeStep],
    rules: &ReshapeRules,
    config: &Config,
    directives: &DocumentDirectives,
    allow_nested: bool,
    expanded_paths: &mut Vec<Vec<String>>,
) -> bool {
    let Some(Item::Value(Value::InlineTable(inline))) = parent.get(key_str) else {
        return false;
    };
    let is_empty = inline.is_empty();
    let inline_tables = resolve_inline_tables(scope_path, config, directives);
    let empty_inline_tables = resolve_expand_flag(
        scope_path,
        directives,
        FormatterOption::ExpandEmptyInlineTables,
        config.cli_overrides.expand_empty_inline_tables,
        config.expand.empty_inline_tables,
        false,
    );
    let nested_inline_tables = resolve_expand_flag(
        scope_path,
        directives,
        FormatterOption::ExpandNestedInlineTables,
        config.cli_overrides.expand_nested_inline_tables,
        config.expand.nested_inline_tables,
        false,
    );
    let explicit_inline_tables = resolve_expand_flag(
        scope_path,
        directives,
        FormatterOption::ExpandExplicitInlineTables,
        config.cli_overrides.expand_explicit_inline_tables,
        config.expand.explicit_inline_tables,
        false,
    );

    if is_empty && !empty_inline_tables {
        return false;
    }

    let depth_eligible =
        rules.should_collapse(table_path, scope_path, directives, &config.cli_overrides)
            == Some(false)
            || rules.has_expand_descendant(
                table_path,
                scope_path,
                directives,
                &config.cli_overrides,
            );
    let list_eligible =
        rules.matched_by_expand_tables(table_path, scope_path, directives, &config.cli_overrides)
            || (explicit_inline_tables
                && rules.has_expand_descendant(
                    table_path,
                    scope_path,
                    directives,
                    &config.cli_overrides,
                ));

    let eligible = if inline_tables {
        depth_eligible
    } else {
        explicit_inline_tables && list_eligible
    };
    if !eligible {
        return false;
    }

    // nested_inline_tables = false expands only a root inline table. An inline
    // table already under a [table] header stays inline unless expand.tables
    // selects it, so the outer-only form is stable on the next format.
    if !nested_inline_tables && table_path.len() > 1 && !list_eligible {
        return false;
    }

    if is_empty && empty_inline_would_collapse(table_path, scope_path, rules, config, directives) {
        return false;
    }

    let key_comment = parent.key(key_str).and_then(|k| {
        k.leaf_decor()
            .prefix()
            .and_then(|r| r.as_str())
            .map(str::to_owned)
    });
    let Some(Item::Value(Value::InlineTable(inline))) = parent.remove(key_str) else {
        return false;
    };
    let mut expanded = inline_table_to_table(&inline);
    if let Some(comment) = key_comment {
        let trimmed = comment.trim_start_matches('\n');
        if trimmed.contains('#') {
            expanded.decor_mut().set_prefix(trimmed);
        }
    }
    parent.insert(key_str, Item::Table(expanded));
    expanded_paths.push(table_path.to_vec());

    if allow_nested
        && nested_inline_tables
        && let Some(Item::Table(sub)) = parent.get_mut(key_str)
    {
        let mut child_path = table_path.to_vec();
        let mut child_scope = scope_path.to_vec();
        expand_nested_inline_tables(
            sub,
            &mut child_path,
            &mut child_scope,
            rules,
            config,
            directives,
            expanded_paths,
        );
    } else if allow_nested && let Some(Item::Table(sub)) = parent.get_mut(key_str) {
        // nested_inline_tables = false: still expand inner tables selected by expand.tables.
        let mut child_path = table_path.to_vec();
        let mut child_scope = scope_path.to_vec();
        expand_explicit_nested_inline_tables(
            sub,
            &mut child_path,
            &mut child_scope,
            rules,
            config,
            directives,
            expanded_paths,
        );
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn expand_nested_inline_tables(
    table: &mut Table,
    table_path: &mut Vec<String>,
    scope_path: &mut Vec<ScopeStep>,
    rules: &ReshapeRules,
    config: &Config,
    directives: &DocumentDirectives,
    expanded_paths: &mut Vec<Vec<String>>,
) {
    let keys: Vec<String> = table
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Value(Value::InlineTable(_)) => Some(k.to_owned()),
            _ => None,
        })
        .collect();
    for key_str in keys {
        table_path.push(key_str.clone());
        scope_path.push(ScopeStep::Key(key_str.clone()));
        if !directives.is_all_disabled(scope_path) {
            expand_inline_table_at(
                table,
                &key_str,
                table_path,
                scope_path,
                rules,
                config,
                directives,
                true,
                expanded_paths,
            );
        }
        table_path.pop();
        scope_path.pop();
    }
}

#[allow(clippy::too_many_arguments)]
fn expand_explicit_nested_inline_tables(
    table: &mut Table,
    table_path: &mut Vec<String>,
    scope_path: &mut Vec<ScopeStep>,
    rules: &ReshapeRules,
    config: &Config,
    directives: &DocumentDirectives,
    expanded_paths: &mut Vec<Vec<String>>,
) {
    let keys: Vec<String> = table
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Value(Value::InlineTable(_)) => Some(k.to_owned()),
            _ => None,
        })
        .collect();
    for key_str in keys {
        table_path.push(key_str.clone());
        scope_path.push(ScopeStep::Key(key_str.clone()));
        let explicit = rules.matched_by_expand_tables(
            table_path,
            scope_path,
            directives,
            &config.cli_overrides,
        ) || rules.has_expand_descendant(
            table_path,
            scope_path,
            directives,
            &config.cli_overrides,
        );
        if explicit && !directives.is_all_disabled(scope_path) {
            expand_inline_table_at(
                table,
                &key_str,
                table_path,
                scope_path,
                rules,
                config,
                directives,
                true,
                expanded_paths,
            );
        }
        table_path.pop();
        scope_path.pop();
    }
}

fn empty_inline_would_collapse(
    path: &[String],
    scope_path: &[ScopeStep],
    rules: &ReshapeRules,
    config: &Config,
    directives: &DocumentDirectives,
) -> bool {
    if rules.should_collapse(path, scope_path, directives, &config.cli_overrides) != Some(true) {
        return false;
    }
    let dir = directives.effective_table_directive(scope_path);
    let empty_tables = config
        .cli_overrides
        .collapse_empty_tables
        .or(dir.collapse_empty_tables)
        .unwrap_or(config.collapse.empty_tables);
    empty_tables && !directives.option_disabled(scope_path, FormatterOption::CollapseEmptyTables)
}

fn comment_lines(raw: &str) -> Option<String> {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            lines.push(trimmed.to_owned());
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(format!("\n{}\n", lines.join("\n")))
    }
}

fn decor_with_comments_or(raw: Option<&str>, fallback: &str) -> String {
    raw.and_then(comment_lines)
        .unwrap_or_else(|| fallback.to_owned())
}

fn inline_table_to_table(inline: &InlineTable) -> Table {
    let mut table = Table::new();
    table.set_implicit(false);
    table.set_dotted(false);
    for (key, value) in inline.iter() {
        let mut cloned = value.clone();
        cloned.decor_mut().set_prefix(decor_with_comments_or(
            value.decor().prefix().and_then(|r| r.as_str()),
            " ",
        ));
        cloned.decor_mut().set_suffix(decor_with_comments_or(
            value.decor().suffix().and_then(|r| r.as_str()),
            "",
        ));
        table.insert(key, Item::Value(cloned));
        if let Some((src_key, _)) = inline.get_key_value(key)
            && let Some(mut dst_key) = table.key_mut(key)
        {
            dst_key.leaf_decor_mut().set_prefix(decor_with_comments_or(
                src_key.leaf_decor().prefix().and_then(|r| r.as_str()),
                "",
            ));
            dst_key.leaf_decor_mut().set_suffix(" ");
        }
    }
    table
}

fn has_direct_entries(table: &Table) -> bool {
    table.iter().any(|(_, item)| match item {
        Item::Value(_) => true,
        Item::Table(sub) => sub.is_dotted(),
        _ => false,
    })
}

fn take_first_entry_comment(table: &mut Table) -> Option<String> {
    let first_key = first_direct_entry_key(table)?;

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
