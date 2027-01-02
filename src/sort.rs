use std::cmp::Ordering;

use toml_edit::{Array, DocumentMut, InlineTable, Item, Key, Table, Value};

use crate::config::{Config, SortMethod, TableKeysOrder};
use crate::directives::{
    DocumentDirectives, FormatterOption, ScopeStep, split_stationary_header_prefix,
};
use crate::format::{
    collect_child_table_order, extract_array_comments, extract_item_comments, prepend_decor_prefix,
};
use crate::schema_order::{Manifest, compare_schema_keys};

/// Compare two strings using the selected [`SortMethod`].
pub(crate) fn compare_str(a: &str, b: &str, method: SortMethod) -> Ordering {
    match method {
        SortMethod::Lexicographic => a.cmp(b),
        SortMethod::VersionSort => version_sort(a, b),
    }
}

/// Compare two strings using `tombi`'s Rust Style Guide `version-sort` algorithm.
///
/// Chunk order:
/// 1. Version operators (`===`, `>=`, `<=`, `==`, `!=`, `~=`, `~>`, `>`, `<`, `=`, `^`, `~`)
///    compared lexicographically among themselves.
/// 2. Separators (`_` and `-`), equal to each other and ahead of alphanumeric chunks.
/// 3. Numeric chunks compared by arbitrary-precision integer value; leading-zero count
///    breaks ties at the very end (more leading zeros sorts earlier).
/// 4. Text chunks compared lexicographically (case-sensitive Unicode order).
/// 5. Shorter prefix sorts earlier.
pub(crate) fn version_sort(a: &str, b: &str) -> Ordering {
    let mut a_rest = a;
    let mut b_rest = b;
    let mut leading_zero_tiebreak = Ordering::Equal;

    loop {
        let a_chunk = next_chunk(a_rest);
        let b_chunk = next_chunk(b_rest);

        match (a_chunk, b_chunk) {
            (None, None) => return leading_zero_tiebreak,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some((ac, ar)), Some((bc, br))) => {
                let ord = match (ac, bc) {
                    (Chunk::Operator(ao), Chunk::Operator(bo)) => ao.cmp(bo),
                    (Chunk::Separator, Chunk::Separator) => Ordering::Equal,
                    (Chunk::Number(an), Chunk::Number(bn)) => {
                        let (val_ord, lz_ord) = cmp_number_digits(an, bn);
                        if val_ord == Ordering::Equal && leading_zero_tiebreak == Ordering::Equal {
                            leading_zero_tiebreak = lz_ord;
                        }
                        val_ord
                    }
                    (Chunk::Text(at), Chunk::Text(bt)) => at.cmp(bt),
                    (ac, bc) => ac.rank().cmp(&bc.rank()),
                };

                if ord != Ordering::Equal {
                    return ord;
                }

                a_rest = ar;
                b_rest = br;
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Chunk<'a> {
    Operator(&'a str),
    Separator,
    Number(&'a str),
    Text(&'a str),
}

impl Chunk<'_> {
    fn rank(self) -> u8 {
        match self {
            Chunk::Operator(_) => 0,
            Chunk::Separator => 1,
            Chunk::Number(_) => 2,
            Chunk::Text(_) => 3,
        }
    }
}

const VERSION_OPERATORS: &[&str] = &[
    "===", ">=", "<=", "==", "!=", "~=", "~>", ">", "<", "=", "^", "~",
];

fn match_operator(s: &str) -> Option<&'static str> {
    VERSION_OPERATORS
        .iter()
        .copied()
        .find(|op| s.starts_with(op))
}

fn next_chunk(s: &str) -> Option<(Chunk<'_>, &str)> {
    if s.is_empty() {
        return None;
    }

    if let Some(op) = match_operator(s) {
        return Some((Chunk::Operator(op), &s[op.len()..]));
    }

    let first = s.as_bytes()[0];
    if first == b'_' || first == b'-' {
        return Some((Chunk::Separator, &s[1..]));
    }

    if first.is_ascii_digit() {
        let len = s.bytes().take_while(u8::is_ascii_digit).count();
        return Some((Chunk::Number(&s[..len]), &s[len..]));
    }

    let mut end = 0;
    while end < s.len() {
        let rest = &s[end..];
        let b = rest.as_bytes()[0];
        if end > 0
            && (b == b'_' || b == b'-' || b.is_ascii_digit() || match_operator(rest).is_some())
        {
            break;
        }
        let ch_len = rest.chars().next().map_or(1, char::len_utf8);
        end += ch_len;
    }
    Some((Chunk::Text(&s[..end]), &s[end..]))
}

fn cmp_number_digits(a: &str, b: &str) -> (Ordering, Ordering) {
    let a_trimmed = a.trim_start_matches('0');
    let b_trimmed = b.trim_start_matches('0');
    let val_ord = a_trimmed
        .len()
        .cmp(&b_trimmed.len())
        .then_with(|| a_trimmed.cmp(b_trimmed));
    let a_lz = a.len() - a_trimmed.len();
    let b_lz = b.len() - b_trimmed.len();
    // More leading zeros sorts earlier.
    (val_ord, b_lz.cmp(&a_lz))
}

/// Apply enabled sorting passes (`sort_keys`, `sort_tables`, `sort_arrays`,
/// `sort_inline_tables`) to `doc`, honoring **Comment Directives** and explicit CLI flags.
pub(crate) fn sort_document(
    doc: &mut DocumentMut,
    config: &Config,
    directives: &DocumentDirectives,
    manifest: Option<Manifest>,
) {
    let any_directive_sort = directives.doc.table_keys_order.is_some()
        || directives
            .tables
            .values()
            .any(|d| d.table_keys_order.is_some())
        || directives
            .entries
            .values()
            .any(|d| d.table_keys_order.is_some());

    if !config.sort_keys
        && !config.sort_tables
        && !config.sort_arrays
        && !config.sort_inline_tables
        && !any_directive_sort
    {
        return;
    }
    let mut next_pos = 0isize;
    let mut path = Vec::new();
    sort_table_recursive(
        doc.as_table_mut(),
        config,
        directives,
        manifest,
        &mut path,
        &mut next_pos,
    );
}

fn schema_path(path: &[ScopeStep]) -> Vec<String> {
    path.iter()
        .map(|step| match step {
            ScopeStep::Key(key) => key.clone(),
            ScopeStep::Index(idx) => idx.to_string(),
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn compare_keys(
    a: &str,
    b: &str,
    a_src: usize,
    b_src: usize,
    order: TableKeysOrder,
    method: SortMethod,
    manifest: Option<Manifest>,
    path: &[ScopeStep],
) -> Ordering {
    match order {
        TableKeysOrder::Ascending => compare_str(a, b, method),
        TableKeysOrder::Descending => compare_str(a, b, method).reverse(),
        TableKeysOrder::Schema => {
            if let Some(manifest) = manifest {
                compare_schema_keys(manifest, &schema_path(path), a, b, a_src, b_src, method)
            } else {
                compare_str(a, b, method)
            }
        }
    }
}

fn sort_table_recursive(
    table: &mut Table,
    config: &Config,
    directives: &DocumentDirectives,
    manifest: Option<Manifest>,
    path: &mut Vec<ScopeStep>,
    next_pos: &mut isize,
) {
    if directives.is_all_disabled(path) {
        return;
    }
    let cli = &config.cli_overrides;
    let dir = directives.effective_table_directive(path);

    let effective_sort_keys = !directives.option_disabled(path, FormatterOption::SortKeys)
        && cli
            .sort_keys
            .unwrap_or(dir.table_keys_order.is_some() || config.sort_keys);
    let effective_keys_order = if directives.option_disabled(path, FormatterOption::TableKeysOrder)
    {
        TableKeysOrder::Ascending
    } else {
        cli.table_keys_order
            .or(dir.table_keys_order)
            .unwrap_or(config.table_keys_order)
    };
    let effective_method = if directives.option_disabled(path, FormatterOption::SortMethod) {
        config.sort_method
    } else {
        cli.sort_method
            .or(dir.sort_method)
            .unwrap_or(config.sort_method)
    };
    let effective_sort_tables = !directives.option_disabled(path, FormatterOption::SortTables)
        && cli.sort_tables.unwrap_or(config.sort_tables);
    let effective_sort_arrays = !directives.option_disabled(path, FormatterOption::SortArrays)
        && cli.sort_arrays.unwrap_or(config.sort_arrays);
    let effective_sort_inline_tables = !directives
        .option_disabled(path, FormatterOption::SortInlineTables)
        && cli.sort_inline_tables.unwrap_or(config.sort_inline_tables);

    if effective_sort_keys {
        let root_doc_prefix = if path.is_empty() {
            detach_root_doc_directive_prefix(table)
        } else {
            None
        };
        sort_keys_in_place(
            table,
            directives,
            path,
            effective_keys_order,
            effective_method,
            manifest,
        );
        if let Some(prefix) = root_doc_prefix {
            reattach_root_doc_directive_prefix(table, &prefix);
        }
    }

    let entry_keys: Vec<String> = table
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Value(_) => Some(k.to_owned()),
            _ => None,
        })
        .collect();
    for key_str in entry_keys {
        path.push(ScopeStep::Key(key_str.clone()));
        let entry_mask = directives.disabled_options(path);
        if entry_mask.is_all() {
            path.pop();
            continue;
        }
        let entry_dir = directives.effective_entry_directive(path);
        let entry_method = if entry_mask.contains(FormatterOption::SortMethod) {
            config.sort_method
        } else {
            cli.sort_method
                .or(entry_dir.sort_method)
                .unwrap_or(effective_method)
        };
        let entry_sort_arrays = !entry_mask.contains(FormatterOption::SortArrays)
            && cli.sort_arrays.unwrap_or(effective_sort_arrays);
        let entry_sort_inline = !entry_mask.contains(FormatterOption::SortInlineTables)
            && cli.sort_inline_tables.unwrap_or_else(|| {
                entry_dir.table_keys_order.is_some() || effective_sort_inline_tables
            });
        let entry_inline_order = if entry_mask.contains(FormatterOption::TableKeysOrder) {
            TableKeysOrder::Ascending
        } else {
            cli.table_keys_order
                .or(entry_dir.table_keys_order)
                .unwrap_or(effective_keys_order)
        };

        if (entry_sort_arrays || entry_sort_inline)
            && let Some(Item::Value(val)) = table.get_mut(&key_str)
        {
            sort_value_recursive(
                val,
                entry_sort_arrays,
                entry_sort_inline,
                entry_inline_order,
                entry_method,
                manifest,
                path,
            );
        }
        path.pop();
    }

    if effective_sort_tables {
        let root_header_prefix = if path.is_empty() && first_leaf_key_path(table).is_none() {
            detach_first_table_header_prefix(table)
        } else {
            None
        };

        let child_keys: Vec<String> = collect_child_table_order(table, false)
            .into_iter()
            .map(|(_, key, _)| key)
            .collect();
        let mut disabled_slots = Vec::with_capacity(child_keys.len());
        for key in &child_keys {
            path.push(ScopeStep::Key(key.clone()));
            disabled_slots
                .push(directives.subtree_disables_option(path, FormatterOption::SortTables));
            path.pop();
        }
        let mut enabled_keys: Vec<String> = child_keys
            .iter()
            .zip(&disabled_slots)
            .filter(|(_, disabled)| !**disabled)
            .map(|(key, _)| key.clone())
            .collect();
        let source_index: Vec<String> = child_keys.clone();
        enabled_keys.sort_by(|a, b| {
            let a_src = source_index.iter().position(|k| k == a).unwrap_or(0);
            let b_src = source_index.iter().position(|k| k == b).unwrap_or(0);
            compare_keys(
                a,
                b,
                a_src,
                b_src,
                effective_keys_order,
                effective_method,
                manifest,
                path,
            )
        });
        let mut enabled_iter = enabled_keys.into_iter();
        let mut ordered_keys = Vec::with_capacity(child_keys.len());
        for (key, disabled) in child_keys.into_iter().zip(disabled_slots) {
            if disabled {
                ordered_keys.push(key);
            } else if let Some(next) = enabled_iter.next() {
                ordered_keys.push(next);
            }
        }

        // Sort dotted sub-tables when present.
        let dotted_keys: Vec<String> = table
            .iter()
            .filter_map(|(k, item)| match item {
                Item::Table(sub) if sub.is_dotted() => Some(k.to_owned()),
                _ => None,
            })
            .collect();
        for key in dotted_keys {
            path.push(ScopeStep::Key(key.clone()));
            if let Some(Item::Table(sub)) = table.get_mut(&key) {
                sort_table_recursive(sub, config, directives, manifest, path, next_pos);
            }
            path.pop();
        }

        for key in ordered_keys {
            recurse_child_scope(
                table, &key, config, directives, manifest, path, next_pos, true,
            );
        }
        if let Some(prefix) = root_header_prefix {
            reattach_first_table_header_prefix(table, &prefix);
        }
        return;
    }

    let child_keys: Vec<String> = table
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Table(_) | Item::ArrayOfTables(_) => Some(k.to_owned()),
            _ => None,
        })
        .collect();
    for key in child_keys {
        recurse_child_scope(
            table, &key, config, directives, manifest, path, next_pos, false,
        );
    }
}

fn sort_keys_in_place(
    table: &mut Table,
    directives: &DocumentDirectives,
    path: &[ScopeStep],
    order: TableKeysOrder,
    method: SortMethod,
    manifest: Option<Manifest>,
) {
    let has_disabled_entry = table.iter().any(|(key, item)| {
        let sortable =
            matches!(item, Item::Value(_)) || matches!(item, Item::Table(sub) if sub.is_dotted());
        if !sortable {
            return false;
        }
        let mut scoped = path.to_vec();
        scoped.push(ScopeStep::Key(key.to_owned()));
        directives.subtree_disables_option(&scoped, FormatterOption::SortKeys)
    });
    if !has_disabled_entry && order != TableKeysOrder::Schema {
        table.sort_values_by(|k1, _, k2, _| {
            compare_keys(k1.get(), k2.get(), 0, 0, order, method, manifest, path)
        });
        return;
    }

    let keys: Vec<String> = table.iter().map(|(k, _)| k.to_owned()).collect();
    let mut original: Vec<(Key, Item)> = Vec::with_capacity(keys.len());
    for key in &keys {
        if let Some(pair) = table.remove_entry(key) {
            original.push(pair);
        }
    }

    let mut enabled_items: Vec<(Key, Item)> = Vec::new();
    let mut slots: Vec<Option<(Key, Item)>> = Vec::with_capacity(original.len());
    for (key, item) in original {
        let sortable =
            matches!(&item, Item::Value(_)) || matches!(&item, Item::Table(sub) if sub.is_dotted());
        let mut scoped = path.to_vec();
        scoped.push(ScopeStep::Key(key.get().to_owned()));
        if sortable && !directives.subtree_disables_option(&scoped, FormatterOption::SortKeys) {
            enabled_items.push((key, item));
            slots.push(None);
        } else {
            slots.push(Some((key, item)));
        }
    }

    let source_keys: Vec<String> = keys.clone();
    enabled_items.sort_by(|(k1, _), (k2, _)| {
        let a_src = source_keys.iter().position(|k| k == k1.get()).unwrap_or(0);
        let b_src = source_keys.iter().position(|k| k == k2.get()).unwrap_or(0);
        compare_keys(
            k1.get(),
            k2.get(),
            a_src,
            b_src,
            order,
            method,
            manifest,
            path,
        )
    });
    let mut enabled_iter = enabled_items.into_iter();
    for slot in slots {
        if let Some((key, item)) = slot {
            table.insert_formatted(&key, item);
        } else if let Some((key, item)) = enabled_iter.next() {
            table.insert_formatted(&key, item);
        }
    }
}

fn sort_value_recursive(
    val: &mut Value,
    sort_arrays_enabled: bool,
    sort_inline_enabled: bool,
    inline_order: TableKeysOrder,
    method: SortMethod,
    manifest: Option<Manifest>,
    path: &[ScopeStep],
) {
    match val {
        Value::Array(arr) => {
            for (idx, elem) in arr.iter_mut().enumerate() {
                let mut child = path.to_vec();
                child.push(ScopeStep::Index(idx));
                sort_value_recursive(
                    elem,
                    sort_arrays_enabled,
                    sort_inline_enabled,
                    inline_order,
                    method,
                    manifest,
                    &child,
                );
            }
            if sort_arrays_enabled {
                sort_array(arr, method);
            }
        }
        Value::InlineTable(tbl) => {
            let keys: Vec<String> = tbl.iter().map(|(k, _)| k.to_owned()).collect();
            for key in keys {
                let mut child = path.to_vec();
                child.push(ScopeStep::Key(key.clone()));
                if let Some(v) = tbl.get_mut(&key) {
                    sort_value_recursive(
                        v,
                        sort_arrays_enabled,
                        sort_inline_enabled,
                        inline_order,
                        method,
                        manifest,
                        &child,
                    );
                }
            }
            if sort_inline_enabled {
                sort_inline_table(tbl, inline_order, method, manifest, path);
            }
        }
        _ => {}
    }
}

fn format_sorted_prefix_suffix(leading: &[String], inline: Option<String>) -> (String, String) {
    let mut prefix = String::new();
    for line in leading {
        prefix.push('\n');
        prefix.push_str(line);
    }
    prefix.push('\n');
    let suffix = match inline {
        Some(c) => format!(" {c}"),
        None => String::new(),
    };
    (prefix, suffix)
}

fn sorted_container_trailing(
    footer: &[String],
    has_comments: bool,
    had_trailing_comma: bool,
) -> String {
    if !footer.is_empty() {
        let mut trailing = String::new();
        for line in footer {
            trailing.push('\n');
            trailing.push_str(line);
        }
        trailing.push('\n');
        trailing
    } else if has_comments || had_trailing_comma {
        "\n".to_owned()
    } else {
        String::new()
    }
}

fn sort_child_table(
    sub: &mut Table,
    config: &Config,
    directives: &DocumentDirectives,
    manifest: Option<Manifest>,
    path: &mut Vec<ScopeStep>,
    next_pos: &mut isize,
    assign_positions: bool,
) {
    if assign_positions {
        sub.set_position(Some(*next_pos));
        *next_pos += 1;
    }
    if directives.is_all_disabled(path) {
        if assign_positions {
            renumber_disabled_subtree(sub, path, next_pos);
        }
    } else {
        sort_table_recursive(sub, config, directives, manifest, path, next_pos);
        if assign_positions && directives.option_disabled(path, FormatterOption::SortTables) {
            renumber_disabled_subtree(sub, path, next_pos);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn recurse_child_scope(
    table: &mut Table,
    key: &str,
    config: &Config,
    directives: &DocumentDirectives,
    manifest: Option<Manifest>,
    path: &mut Vec<ScopeStep>,
    next_pos: &mut isize,
    assign_positions: bool,
) {
    path.push(ScopeStep::Key(key.to_owned()));
    match table.get_mut(key) {
        Some(Item::Table(sub)) => {
            sort_child_table(
                sub,
                config,
                directives,
                manifest,
                path,
                next_pos,
                assign_positions,
            );
        }
        Some(Item::ArrayOfTables(aot)) => {
            for (idx, sub) in aot.iter_mut().enumerate() {
                path.push(ScopeStep::Index(idx));
                sort_child_table(
                    sub,
                    config,
                    directives,
                    manifest,
                    path,
                    next_pos,
                    assign_positions,
                );
                path.pop();
            }
        }
        _ => {}
    }
    path.pop();
}

fn renumber_disabled_subtree(table: &mut Table, path: &mut Vec<ScopeStep>, next_pos: &mut isize) {
    for (_, key, _) in collect_child_table_order(table, false) {
        path.push(ScopeStep::Key(key.clone()));
        match table.get_mut(&key) {
            Some(Item::Table(sub)) => {
                sub.set_position(Some(*next_pos));
                *next_pos += 1;
                renumber_disabled_subtree(sub, path, next_pos);
            }
            Some(Item::ArrayOfTables(aot)) => {
                for (idx, sub) in aot.iter_mut().enumerate() {
                    path.push(ScopeStep::Index(idx));
                    sub.set_position(Some(*next_pos));
                    *next_pos += 1;
                    renumber_disabled_subtree(sub, path, next_pos);
                    path.pop();
                }
            }
            _ => {}
        }
        path.pop();
    }
}

fn sort_array(arr: &mut Array, method: SortMethod) {
    if arr.len() <= 1 {
        return;
    }

    let outer_decor = arr.decor().clone();
    let had_trailing_comma = arr.trailing_comma();
    let raw_trailing = arr.trailing().as_str().unwrap_or("").to_owned();
    let mut comments = extract_array_comments(arr, &raw_trailing);

    let mut items: Vec<(Value, Vec<String>, Option<String>)> = arr
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, elem)| {
            (
                elem,
                std::mem::take(&mut comments.leading[i]),
                comments.inline[i].take(),
            )
        })
        .collect();

    items.sort_by(|a, b| compare_value(&a.0, &b.0, method));

    let has_comments = comments.has_any;
    let mut sorted = Array::new();
    for (i, (mut elem, leading, inline)) in items.into_iter().enumerate() {
        if has_comments {
            let (prefix, suffix) = format_sorted_prefix_suffix(&leading, inline);
            elem.decor_mut().set_prefix(prefix);
            elem.decor_mut().set_suffix(suffix);
        } else {
            elem.decor_mut().set_prefix(if i == 0 { "" } else { " " });
            elem.decor_mut().set_suffix("");
        }
        sorted.push_formatted(elem);
    }

    sorted.set_trailing_comma(had_trailing_comma);
    sorted.set_trailing(sorted_container_trailing(
        &comments.footer,
        has_comments,
        had_trailing_comma,
    ));
    *sorted.decor_mut() = outer_decor;

    *arr = sorted;
}

fn sort_inline_table(
    tbl: &mut InlineTable,
    order: TableKeysOrder,
    method: SortMethod,
    manifest: Option<Manifest>,
    path: &[ScopeStep],
) {
    if tbl.len() <= 1 {
        return;
    }

    let outer_decor = tbl.decor().clone();
    let had_trailing_comma = tbl.trailing_comma();
    let raw_trailing = tbl.trailing().as_str().unwrap_or("").to_owned();

    let raw_entries: Vec<(toml_edit::Key, Value)> = tbl
        .iter()
        .map(|(k, v)| {
            let key = tbl
                .key(k)
                .cloned()
                .unwrap_or_else(|| toml_edit::Key::new(k));
            (key, v.clone())
        })
        .collect();

    let mut comments = extract_item_comments(
        raw_entries.iter().map(|(key, val)| {
            (
                key.leaf_decor()
                    .prefix()
                    .and_then(|r| r.as_str())
                    .unwrap_or("")
                    .to_owned(),
                val.decor()
                    .suffix()
                    .and_then(|r| r.as_str())
                    .unwrap_or("")
                    .to_owned(),
            )
        }),
        &raw_trailing,
    );

    let mut items: Vec<(toml_edit::Key, Value, Vec<String>, Option<String>)> = raw_entries
        .into_iter()
        .enumerate()
        .map(|(i, (key, val))| {
            (
                key,
                val,
                std::mem::take(&mut comments.leading[i]),
                comments.inline[i].take(),
            )
        })
        .collect();

    let source_keys: Vec<String> = items.iter().map(|item| item.0.get().to_owned()).collect();
    items.sort_by(|a, b| {
        let a_src = source_keys.iter().position(|k| k == a.0.get()).unwrap_or(0);
        let b_src = source_keys.iter().position(|k| k == b.0.get()).unwrap_or(0);
        compare_keys(
            a.0.get(),
            b.0.get(),
            a_src,
            b_src,
            order,
            method,
            manifest,
            path,
        )
    });

    let has_comments = comments.has_any;
    let mut sorted = InlineTable::new();
    for (mut key, mut val, leading, inline) in items {
        if has_comments {
            let (prefix, suffix) = format_sorted_prefix_suffix(&leading, inline);
            key.leaf_decor_mut().set_prefix(prefix);
            key.leaf_decor_mut().set_suffix(" ");
            val.decor_mut().set_prefix(" ");
            val.decor_mut().set_suffix(suffix);
        } else {
            key.leaf_decor_mut().set_prefix(" ");
            key.leaf_decor_mut().set_suffix(" ");
            val.decor_mut().set_prefix(" ");
            val.decor_mut().set_suffix("");
        }
        sorted.insert_formatted(&key, val);
    }

    sorted.set_trailing_comma(had_trailing_comma);
    sorted.set_trailing(sorted_container_trailing(
        &comments.footer,
        has_comments,
        had_trailing_comma,
    ));
    *sorted.decor_mut() = outer_decor;

    *tbl = sorted;
}

/// Compare two TOML values with a deterministic, strictly transitive total order:
/// `Boolean < Number (Integer/Float numerically, NaN last) < Datetime < String < Array < InlineTable`.
pub(crate) fn compare_value(a: &Value, b: &Value, method: SortMethod) -> Ordering {
    let rank_ord = value_kind_rank(a).cmp(&value_kind_rank(b));
    if rank_ord != Ordering::Equal {
        return rank_ord;
    }

    match (a, b) {
        (Value::Boolean(bool_a), Value::Boolean(bool_b)) => bool_a.value().cmp(bool_b.value()),
        (Value::Integer(ia), Value::Integer(ib)) => ia.value().cmp(ib.value()),
        (Value::Float(fa), Value::Float(fb)) => cmp_floats(*fa.value(), *fb.value()),
        (Value::Integer(ia), Value::Float(fb)) => cmp_int_float(*ia.value(), *fb.value()),
        (Value::Float(fa), Value::Integer(ib)) => cmp_int_float(*ib.value(), *fa.value()).reverse(),
        (Value::Datetime(da), Value::Datetime(db)) => compare_datetime(da.value(), db.value()),
        (Value::String(sa), Value::String(sb)) => compare_str(sa.value(), sb.value(), method),
        (Value::Array(aa), Value::Array(ab)) => {
            for (ea, eb) in aa.iter().zip(ab.iter()) {
                let ord = compare_value(ea, eb, method);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            aa.len().cmp(&ab.len())
        }
        (Value::InlineTable(ta), Value::InlineTable(tb)) => {
            for ((ka, va), (kb, vb)) in ta.iter().zip(tb.iter()) {
                let k_ord = compare_str(ka, kb, method);
                if k_ord != Ordering::Equal {
                    return k_ord;
                }
                let v_ord = compare_value(va, vb, method);
                if v_ord != Ordering::Equal {
                    return v_ord;
                }
            }
            ta.len().cmp(&tb.len())
        }
        _ => unreachable!("matching value_kind_rank covers all pairs"),
    }
}

fn value_kind_rank(val: &Value) -> u8 {
    match val {
        Value::Boolean(_) => 0,
        Value::Integer(_) | Value::Float(_) => 1,
        Value::Datetime(_) => 2,
        Value::String(_) => 3,
        Value::Array(_) => 4,
        Value::InlineTable(_) => 5,
    }
}

fn cmp_floats(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => a.total_cmp(&b),
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.total_cmp(&b),
    }
}

/// Exact comparison between `i64` and `f64`, sorting `NaN` last and breaking exact
/// numeric ties with `Integer < Float`.
fn cmp_int_float(i: i64, f: f64) -> Ordering {
    if f.is_nan() {
        return Ordering::Less;
    }
    if f.is_infinite() {
        return if f.is_sign_positive() {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    if i < 0 && f >= 0.0 {
        return Ordering::Less;
    }
    if i >= 0 && f < 0.0 {
        return Ordering::Greater;
    }
    // 2^63 and -2^63 are represented exactly in IEEE 754 f64.
    const I64_MAX_PLUS_ONE: f64 = 9_223_372_036_854_775_808.0;
    const I64_MIN_F64: f64 = -9_223_372_036_854_775_808.0;
    if f >= I64_MAX_PLUS_ONE {
        return Ordering::Less;
    }
    if f < I64_MIN_F64 {
        return Ordering::Greater;
    }
    let integer_part = f.trunc() as i64;
    let ord = i.cmp(&integer_part);
    if ord != Ordering::Equal {
        return ord;
    }
    let fraction = f.fract();
    if fraction > 0.0 {
        Ordering::Less
    } else if fraction < 0.0 {
        Ordering::Greater
    } else {
        // Exact numeric tie: Integer sorts before Float.
        Ordering::Less
    }
}

fn compare_datetime(a: &toml_edit::Datetime, b: &toml_edit::Datetime) -> Ordering {
    let rank = |dt: &toml_edit::Datetime| -> u8 {
        match (dt.date.is_some(), dt.time.is_some(), dt.offset.is_some()) {
            (true, false, _) => 0,    // Local Date
            (true, true, false) => 1, // Local Date-Time
            (true, true, true) => 2,  // Offset Date-Time
            (false, true, _) => 3,    // Local Time
            (false, false, _) => 4,
        }
    };
    let ra = rank(a);
    let rb = rank(b);
    if ra != rb {
        return ra.cmp(&rb);
    }

    match ra {
        0 => {
            let da = a.date.unwrap();
            let db = b.date.unwrap();
            (da.year, da.month, da.day).cmp(&(db.year, db.month, db.day))
        }
        1 => {
            let da = a.date.unwrap();
            let db = b.date.unwrap();
            let ta = a.time.unwrap();
            let tb = b.time.unwrap();
            (
                da.year,
                da.month,
                da.day,
                ta.hour,
                ta.minute,
                ta.second.unwrap_or(0),
                ta.nanosecond.unwrap_or(0),
            )
                .cmp(&(
                    db.year,
                    db.month,
                    db.day,
                    tb.hour,
                    tb.minute,
                    tb.second.unwrap_or(0),
                    tb.nanosecond.unwrap_or(0),
                ))
        }
        2 => {
            let utc_key = |dt: &toml_edit::Datetime| -> (i64, u32) {
                let d = dt.date.unwrap();
                let t = dt.time.unwrap();
                let offset_secs = match dt.offset.unwrap() {
                    toml_edit::Offset::Z => 0i64,
                    toml_edit::Offset::Custom { minutes } => i64::from(minutes) * 60,
                };
                let secs = days_from_civil(d.year, d.month, d.day) * 86_400
                    + i64::from(t.hour) * 3_600
                    + i64::from(t.minute) * 60
                    + i64::from(t.second.unwrap_or(0))
                    - offset_secs;
                (secs, t.nanosecond.unwrap_or(0))
            };
            utc_key(a).cmp(&utc_key(b))
        }
        3 => {
            let ta = a.time.unwrap();
            let tb = b.time.unwrap();
            (
                ta.hour,
                ta.minute,
                ta.second.unwrap_or(0),
                ta.nanosecond.unwrap_or(0),
            )
                .cmp(&(
                    tb.hour,
                    tb.minute,
                    tb.second.unwrap_or(0),
                    tb.nanosecond.unwrap_or(0),
                ))
        }
        _ => Ordering::Equal,
    }
}

/// Convert a proleptic Gregorian calendar date to days since 1970-01-01.
fn days_from_civil(year: u16, month: u8, day: u8) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(month);
    let d = i64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn first_leaf_key_path(table: &Table) -> Option<Vec<String>> {
    for (k, item) in table.iter() {
        match item {
            Item::Value(_) => return Some(vec![k.to_owned()]),
            Item::Table(sub) if sub.is_dotted() => {
                if let Some(mut rest) = first_leaf_key_path(sub) {
                    rest.insert(0, k.to_owned());
                    return Some(rest);
                }
            }
            _ => {}
        }
    }
    None
}

fn detach_root_doc_directive_prefix(table: &mut Table) -> Option<String> {
    let first_path = first_leaf_key_path(table)?;
    let mut key_mut = get_leaf_key_mut(table, &first_path)?;
    let raw = key_mut.leaf_decor().prefix()?.as_str()?.to_owned();
    let (stationary, remainder) = split_stationary_header_prefix(&raw)?;
    key_mut.leaf_decor_mut().set_prefix(remainder);
    Some(stationary)
}

fn first_visible_table_decor_mut(table: &mut Table) -> Option<&mut toml_edit::Decor> {
    let (_, key, is_aot) = collect_child_table_order(table, false).into_iter().next()?;
    if is_aot {
        match table.get_mut(&key) {
            Some(Item::ArrayOfTables(aot)) => aot.get_mut(0).map(Table::decor_mut),
            _ => None,
        }
    } else {
        match table.get_mut(&key) {
            Some(Item::Table(sub)) => Some(sub.decor_mut()),
            _ => None,
        }
    }
}

fn detach_first_table_header_prefix(table: &mut Table) -> Option<String> {
    let decor = first_visible_table_decor_mut(table)?;
    let raw = decor.prefix()?.as_str()?.to_owned();
    let (stationary, remainder) = split_stationary_header_prefix(&raw)?;
    decor.set_prefix(remainder);
    Some(stationary)
}

fn reattach_first_table_header_prefix(table: &mut Table, prefix: &str) {
    if let Some(decor) = first_visible_table_decor_mut(table) {
        prepend_decor_prefix(decor, prefix);
    }
}

fn reattach_root_doc_directive_prefix(table: &mut Table, prefix: &str) {
    let Some(first_path) = first_leaf_key_path(table) else {
        return;
    };
    if let Some(mut key_mut) = get_leaf_key_mut(table, &first_path) {
        prepend_decor_prefix(key_mut.leaf_decor_mut(), prefix);
    }
}

fn get_leaf_key_mut<'a>(table: &'a mut Table, path: &[String]) -> Option<toml_edit::KeyMut<'a>> {
    let (last, parents) = path.split_last()?;
    let mut cur = table;
    for seg in parents {
        cur = cur.get_mut(seg)?.as_table_mut()?;
    }
    cur.key_mut(last)
}
