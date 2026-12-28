use std::cmp::Ordering;

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, Value};

use crate::config::{ArrayOfTablesRule, ArraySortBy, Config, SortMethod, SortOrder, abs_path};
use crate::directives::{
    DocumentDirectives, FormatterOption, ScopeStep, is_foreign_header_line, is_value_directive_line,
};
use crate::editorconfig::match_glob;
use crate::format::{FileContext, collect_child_table_order};
use crate::sort::compare_value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PathSegment {
    Key(String),
    WildcardKey,
    WildcardIndex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum NodeStep {
    Key(String),
    Index(usize),
}

enum SortKey {
    Scalar(Value),
    Trailing,
}

pub(crate) struct AotSnapshot {
    path: Vec<NodeStep>,
    order: SortOrder,
    method: SortMethod,
    keys: Vec<SortKey>,
    fixed_slots: Vec<bool>,
}

struct CompiledRule<'a> {
    rule: &'a ArrayOfTablesRule,
    segments: Vec<PathSegment>,
}

/// Parse the supported JSONPath subset: `$`, `.name`, `['name']`, `[*]`, `.*`.
pub(crate) fn parse_json_path(input: &str) -> Result<Vec<PathSegment>, String> {
    let mut rest = input
        .strip_prefix('$')
        .ok_or_else(|| format!("JSONPath must start with '$', got \"{input}\""))?;

    let mut segments = Vec::new();
    while !rest.is_empty() {
        if let Some(after_dot) = rest.strip_prefix('.') {
            if let Some(after_star) = after_dot.strip_prefix('*') {
                if !after_star.is_empty()
                    && !after_star.starts_with('.')
                    && !after_star.starts_with('[')
                {
                    return Err(format!("invalid wildcard segment in JSONPath \"{input}\""));
                }
                segments.push(PathSegment::WildcardKey);
                rest = after_star;
            } else {
                let len = after_dot
                    .bytes()
                    .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-')
                    .count();
                if len == 0 {
                    return Err(format!("invalid property segment in JSONPath \"{input}\""));
                }
                segments.push(PathSegment::Key(after_dot[..len].to_owned()));
                rest = &after_dot[len..];
            }
        } else if let Some(after_bracket) = rest.strip_prefix('[') {
            if let Some(after_wild) = after_bracket.strip_prefix("*]") {
                segments.push(PathSegment::WildcardIndex);
                rest = after_wild;
            } else if let Some(after_quote) = after_bracket.strip_prefix('\'') {
                let mut key = String::new();
                let mut chars = after_quote.char_indices();
                let mut end_idx = None;
                while let Some((idx, ch)) = chars.next() {
                    if ch == '\\' {
                        let (_, escaped) = chars.next().ok_or_else(|| {
                            format!("unterminated escape in JSONPath \"{input}\"")
                        })?;
                        match escaped {
                            '\'' | '\\' => key.push(escaped),
                            other => {
                                return Err(format!(
                                    "unsupported escape '\\{other}' in JSONPath \"{input}\""
                                ));
                            }
                        }
                    } else if ch == '\'' {
                        end_idx = Some(idx);
                        break;
                    } else {
                        key.push(ch);
                    }
                }
                let close_quote =
                    end_idx.ok_or_else(|| format!("unclosed quote in JSONPath \"{input}\""))?;
                let after_key = &after_quote[close_quote + 1..];
                let after_close = after_key
                    .strip_prefix(']')
                    .ok_or_else(|| format!("expected closing ']' in JSONPath \"{input}\""))?;
                segments.push(PathSegment::Key(key));
                rest = after_close;
            } else {
                return Err(format!("invalid bracket segment in JSONPath \"{input}\""));
            }
        } else {
            return Err(format!("unexpected token in JSONPath \"{input}\""));
        }
    }

    Ok(segments)
}

/// Capture sort keys for every `[[...]]` array matching an active rule **before**
/// `sort_document` reorders keys or tables, honoring **Comment Directives** and CLI overrides.
pub(crate) fn capture_sort_keys(
    doc: &DocumentMut,
    config: &Config,
    file_context: &FileContext,
    directives: &DocumentDirectives,
) -> Vec<AotSnapshot> {
    let any_directive_aot = directives.doc.array_tables_order.is_some()
        || directives
            .aot_groups
            .values()
            .any(|d| d.array_tables_order.is_some())
        || directives
            .tables
            .values()
            .any(|d| d.array_tables_order.is_some());

    if config.sort.array_of_tables.is_empty() && !any_directive_aot {
        return Vec::new();
    }

    let compiled: Vec<CompiledRule<'_>> = config
        .sort
        .array_of_tables
        .iter()
        .filter(|rule| rule_matches_file(rule, file_context))
        .filter_map(|rule| {
            let segments = parse_json_path(&rule.path).ok()?;
            Some(CompiledRule { rule, segments })
        })
        .collect();

    if compiled.is_empty() && !any_directive_aot {
        return Vec::new();
    }

    let mut path = Vec::new();
    let mut snapshots = Vec::new();
    collect_table_snapshots(
        doc.as_table(),
        config,
        directives,
        &compiled,
        &mut path,
        &mut snapshots,
    );
    snapshots
}

fn collect_table_snapshots(
    table: &Table,
    config: &Config,
    directives: &DocumentDirectives,
    rules: &[CompiledRule<'_>],
    path: &mut Vec<NodeStep>,
    out: &mut Vec<AotSnapshot>,
) {
    if !path.is_empty() && directives.is_all_disabled(&node_path_to_scope(path)) {
        return;
    }
    let cli = &config.cli_overrides;
    for (key, item) in table.iter() {
        path.push(NodeStep::Key(key.to_owned()));
        match item {
            Item::Table(sub) => {
                collect_table_snapshots(sub, config, directives, rules, path, out);
            }
            Item::ArrayOfTables(aot) => {
                // Recurse into elements first so snapshots are ordered bottom-up.
                for (idx, sub) in aot.iter().enumerate() {
                    path.push(NodeStep::Index(idx));
                    if !directives.is_all_disabled(&node_path_to_scope(path)) {
                        collect_table_snapshots(sub, config, directives, rules, path, out);
                    }
                    path.pop();
                }

                if aot.len() > 1 {
                    let scope_path = node_path_to_scope(path);
                    let aot_dir = directives.effective_aot_directive(&scope_path);
                    if directives.option_disabled(&scope_path, FormatterOption::ArrayTablesOrder) {
                        path.pop();
                        continue;
                    }
                    // Element-scoped directive comments are slot-stationary;
                    // pin their elements so the directive stays attached and
                    // keeps its element scope after reordering.
                    let fixed_slots: Vec<bool> = (0..aot.len())
                        .map(|idx| {
                            let mut elem_path = scope_path.clone();
                            elem_path.push(ScopeStep::Index(idx));
                            directives.tables.contains_key(&elem_path)
                                || directives.subtree_disables_option(
                                    &elem_path,
                                    FormatterOption::ArrayTablesOrder,
                                )
                        })
                        .collect();

                    if let Some(matched) = rules.iter().find(|r| match_path(&r.segments, path)) {
                        let order = aot_dir.array_tables_order.unwrap_or(matched.rule.order);
                        let method = cli
                            .sort_method
                            .or(aot_dir.sort_method)
                            .or(matched.rule.method)
                            .unwrap_or(config.sort_method);
                        let keys = aot
                            .iter()
                            .map(|elem| extract_sort_key(elem, &matched.rule.by))
                            .collect();
                        out.push(AotSnapshot {
                            path: path.clone(),
                            order,
                            method,
                            keys,
                            fixed_slots: fixed_slots.clone(),
                        });
                    } else if let Some(order) = aot_dir.array_tables_order {
                        let method = cli
                            .sort_method
                            .or(aot_dir.sort_method)
                            .unwrap_or(config.sort_method);
                        let keys = aot
                            .iter()
                            .map(|elem| extract_sort_key(elem, &ArraySortBy::FirstKey))
                            .collect();
                        out.push(AotSnapshot {
                            path: path.clone(),
                            order,
                            method,
                            keys,
                            fixed_slots,
                        });
                    }
                }
            }
            _ => {}
        }
        path.pop();
    }
}

fn node_path_to_scope(path: &[NodeStep]) -> Vec<ScopeStep> {
    path.iter()
        .map(|s| match s {
            NodeStep::Key(k) => ScopeStep::Key(k.clone()),
            NodeStep::Index(i) => ScopeStep::Index(*i),
        })
        .collect()
}

fn match_path(pattern: &[PathSegment], node: &[NodeStep]) -> bool {
    if pattern.len() != node.len() {
        return false;
    }
    pattern
        .iter()
        .zip(node.iter())
        .all(|(seg, step)| match (seg, step) {
            (PathSegment::Key(p), NodeStep::Key(n)) => p == n,
            (PathSegment::WildcardKey, NodeStep::Key(_)) => true,
            (PathSegment::WildcardIndex, NodeStep::Index(_)) => true,
            _ => false,
        })
}

fn extract_sort_key(table: &Table, by: &ArraySortBy) -> SortKey {
    match by {
        ArraySortBy::FirstKey => table
            .iter()
            .find(|(_, item)| is_entry_item(item))
            .map_or(SortKey::Trailing, |(_, item)| extract_first_scalar(item)),
        ArraySortBy::Key(key) => {
            if let Some(item) = table.get(key) {
                return match item {
                    Item::Value(val) if is_scalar(val) => SortKey::Scalar(val.clone()),
                    _ => SortKey::Trailing,
                };
            }
            table
                .iter()
                .filter(|(_, item)| is_entry_item(item))
                .min_by(|(k1, _), (k2, _)| k1.cmp(k2))
                .map_or(SortKey::Trailing, |(_, item)| extract_first_scalar(item))
        }
    }
}

fn is_entry_item(item: &Item) -> bool {
    matches!(item, Item::Value(_)) || matches!(item, Item::Table(sub) if sub.is_dotted())
}

fn extract_first_scalar(item: &Item) -> SortKey {
    match item {
        Item::Value(val) if is_scalar(val) => SortKey::Scalar(val.clone()),
        Item::Table(sub) if sub.is_dotted() => sub
            .iter()
            .next()
            .map_or(SortKey::Trailing, |(_, child)| extract_first_scalar(child)),
        _ => SortKey::Trailing,
    }
}

fn is_scalar(val: &Value) -> bool {
    matches!(
        val,
        Value::String(_)
            | Value::Integer(_)
            | Value::Float(_)
            | Value::Boolean(_)
            | Value::Datetime(_)
    )
}

/// Apply previously captured `[[...]]` sort snapshots bottom-up.
pub(crate) fn apply_sorted_arrays(doc: &mut DocumentMut, snapshots: Vec<AotSnapshot>) {
    for snapshot in snapshots {
        if let Some(aot) = get_aot_mut(doc.as_table_mut(), &snapshot.path) {
            sort_aot_with_keys(
                aot,
                &snapshot.keys,
                &snapshot.fixed_slots,
                snapshot.order,
                snapshot.method,
            );
        }
    }
}

fn get_aot_mut<'a>(root: &'a mut Table, path: &[NodeStep]) -> Option<&'a mut ArrayOfTables> {
    let (last, parents) = path.split_last()?;
    let last_key = match last {
        NodeStep::Key(k) => k,
        NodeStep::Index(_) => return None,
    };

    let mut cur_table = root;
    let mut i = 0;
    while i < parents.len() {
        let NodeStep::Key(k) = &parents[i] else {
            return None;
        };
        match cur_table.get_mut(k)? {
            Item::Table(sub) => {
                cur_table = sub;
                i += 1;
            }
            Item::ArrayOfTables(aot) => {
                let Some(NodeStep::Index(idx)) = parents.get(i + 1) else {
                    return None;
                };
                cur_table = aot.get_mut(*idx)?;
                i += 2;
            }
            _ => return None,
        }
    }

    match cur_table.get_mut(last_key)? {
        Item::ArrayOfTables(aot) => Some(aot),
        _ => None,
    }
}

fn sort_aot_with_keys(
    aot: &mut ArrayOfTables,
    keys: &[SortKey],
    fixed_slots: &[bool],
    order: SortOrder,
    method: SortMethod,
) {
    let len = aot.len();
    if len <= 1 || len != keys.len() || len != fixed_slots.len() {
        return;
    }

    let mut position_pool: Vec<isize> = Vec::new();
    let mut stationary_prefixes: Vec<String> = Vec::with_capacity(len);
    let mut attached_comments: Vec<String> = Vec::with_capacity(len);
    let mut indices: Vec<usize> = Vec::with_capacity(len);

    for sub in aot.iter() {
        collect_positions(sub, &mut position_pool);
        let raw_prefix = sub.decor().prefix().and_then(|r| r.as_str()).unwrap_or("");
        let (stationary, attached) = split_header_prefix(raw_prefix);
        stationary_prefixes.push(stationary);
        attached_comments.push(attached);
    }

    let mut enabled_indices: Vec<usize> = (0..len).filter(|&i| !fixed_slots[i]).collect();
    enabled_indices.sort_by(|&a, &b| compare_sort_keys(&keys[a], &keys[b], order, method));
    let mut enabled_iter = enabled_indices.into_iter();
    for (slot, &fixed) in fixed_slots.iter().enumerate().take(len) {
        if fixed {
            indices.push(slot);
        } else if let Some(orig) = enabled_iter.next() {
            indices.push(orig);
        }
    }

    let is_identity = indices.iter().enumerate().all(|(slot, &orig)| slot == orig);
    if is_identity {
        return;
    }

    position_pool.sort_unstable();
    let mut pos_iter = position_pool.into_iter();

    let old_tables: Vec<Table> = aot.iter().cloned().collect();
    let mut sorted = ArrayOfTables::new();
    for (slot, &orig) in indices.iter().enumerate() {
        let mut table = old_tables[orig].clone();
        reassign_positions(&mut table, &mut pos_iter);
        let new_prefix = format!("{}{}", stationary_prefixes[slot], attached_comments[orig]);
        table.decor_mut().set_prefix(new_prefix);
        sorted.push(table);
    }

    *aot = sorted;
}

fn rule_matches_file(rule: &ArrayOfTablesRule, file_context: &FileContext) -> bool {
    if rule.files.is_empty() {
        return true;
    }
    let Some(target_path) = file_context.path.as_deref() else {
        return false;
    };

    let abs_target = abs_path(target_path);
    let file_name = abs_target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let rel_path = rule
        .base_dir
        .as_deref()
        .and_then(|base| abs_target.strip_prefix(base).ok())
        .map(|rel| {
            rel.components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        });

    let has_positive = rule.files.iter().any(|p| !p.starts_with('!'));
    let mut included = !has_positive;

    for raw in &rule.files {
        let (negated, pat_raw) = match raw.strip_prefix('!') {
            Some(p) => (true, p),
            None => (false, raw.as_str()),
        };
        let pat = pat_raw
            .strip_prefix("./")
            .or_else(|| pat_raw.strip_prefix('/'))
            .unwrap_or(pat_raw);
        if pat.is_empty() {
            continue;
        }
        let target = if pat.contains('/') {
            rel_path.as_deref()
        } else {
            Some(file_name.as_str())
        };
        if let Some(target_str) = target
            && match_glob_allowing_zero_dirs(pat, target_str)
        {
            included = !negated;
        }
    }

    included
}

fn match_glob_allowing_zero_dirs(pattern: &str, target: &str) -> bool {
    let pat_chars: Vec<char> = pattern.chars().collect();
    let tgt_chars: Vec<char> = target.chars().collect();
    if match_glob(&pat_chars, &tgt_chars) {
        return true;
    }
    for (idx, _) in pattern.match_indices("**/") {
        let collapsed = format!("{}{}", &pattern[..idx], &pattern[idx + 3..]);
        if match_glob_allowing_zero_dirs(&collapsed, target) {
            return true;
        }
    }
    false
}

fn collect_positions(table: &Table, out: &mut Vec<isize>) {
    if let Some(pos) = table.position() {
        out.push(pos);
    }
    for (_, item) in table.iter() {
        match item {
            Item::Table(sub) if !sub.is_dotted() => collect_positions(sub, out),
            Item::ArrayOfTables(aot) => {
                for sub in aot.iter() {
                    collect_positions(sub, out);
                }
            }
            _ => {}
        }
    }
}

fn reassign_positions(table: &mut Table, pool: &mut impl Iterator<Item = isize>) {
    if table.position().is_some()
        && let Some(next_pos) = pool.next()
    {
        table.set_position(Some(next_pos));
    }

    let children = collect_child_table_order(table, true);

    for (_, key, is_aot) in children {
        if is_aot {
            if let Some(Item::ArrayOfTables(aot)) = table.get_mut(&key) {
                for sub in aot.iter_mut() {
                    reassign_positions(sub, pool);
                }
            }
        } else if let Some(Item::Table(sub)) = table.get_mut(&key) {
            reassign_positions(sub, pool);
        }
    }
}

fn compare_sort_keys(a: &SortKey, b: &SortKey, order: SortOrder, method: SortMethod) -> Ordering {
    match (a, b) {
        (SortKey::Trailing, SortKey::Trailing) => Ordering::Equal,
        (SortKey::Trailing, SortKey::Scalar(_)) => Ordering::Greater,
        (SortKey::Scalar(_), SortKey::Trailing) => Ordering::Less,
        (SortKey::Scalar(va), SortKey::Scalar(vb)) => {
            let ord = compare_value(va, vb, method);
            match order {
                SortOrder::Ascending => ord,
                SortOrder::Descending => ord.reverse(),
            }
        }
    }
}

/// Split a `[[...]]` table header's leading prefix into:
/// - `stationary`: blank-line-separated section comments, leading blank lines, `#:` header
///   lines, and `# toml-fmt:` directive lines that stay anchored at the slot.
/// - `attached`: non-directive comment lines directly above the header (no separating blank line)
///   that travel with the block.
fn split_header_prefix(raw: &str) -> (String, String) {
    let lines: Vec<&str> = raw.split_inclusive('\n').collect();
    let mut split_at = lines.len();
    while split_at > 0 {
        let line = lines[split_at - 1];
        if line.trim_start().starts_with('#') {
            split_at -= 1;
        } else {
            break;
        }
    }
    let mut stationary: String = lines[..split_at].concat();
    let mut attached = String::new();
    for line in &lines[split_at..] {
        let trimmed = line.trim_start();
        if is_value_directive_line(trimmed) || is_foreign_header_line(trimmed) {
            stationary.push_str(line);
        } else {
            attached.push_str(line);
        }
    }
    (stationary, attached)
}
