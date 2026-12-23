use std::cmp::Ordering;

use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, Value};

use crate::config::{Config, SortMethod};
use crate::format::split_decor_comments;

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
/// `sort_inline_tables`) to `doc`.
pub(crate) fn sort_document(doc: &mut DocumentMut, config: &Config) {
    if !config.sort_keys && !config.sort_tables && !config.sort_arrays && !config.sort_inline_tables
    {
        return;
    }
    let mut next_pos = 0isize;
    sort_table_recursive(doc.as_table_mut(), config, &mut next_pos);
}

fn sort_table_recursive(table: &mut Table, config: &Config, next_pos: &mut isize) {
    if config.sort_keys {
        table.sort_values_by(|k1, _, k2, _| compare_str(k1.get(), k2.get(), config.sort_method));
    }

    if config.sort_arrays || config.sort_inline_tables {
        for (_, item) in table.iter_mut() {
            if let Item::Value(val) = item {
                sort_value_recursive(val, config);
            }
        }
    }

    if config.sort_tables {
        let mut child_keys: Vec<String> = table
            .iter()
            .filter_map(|(k, item)| match item {
                Item::Table(sub) if !sub.is_dotted() => Some(k.to_owned()),
                Item::ArrayOfTables(_) => Some(k.to_owned()),
                _ => None,
            })
            .collect();
        child_keys.sort_by(|a, b| compare_str(a, b, config.sort_method));

        // Sort dotted sub-tables when keys, arrays, or inline tables need sorting.
        if config.sort_keys || config.sort_arrays || config.sort_inline_tables {
            for (_, item) in table.iter_mut() {
                if let Item::Table(sub) = item
                    && sub.is_dotted()
                {
                    sort_table_recursive(sub, config, next_pos);
                }
            }
        }

        for key in child_keys {
            match table.get_mut(&key) {
                Some(Item::Table(sub)) => {
                    sub.set_position(Some(*next_pos));
                    *next_pos += 1;
                    sort_table_recursive(sub, config, next_pos);
                }
                Some(Item::ArrayOfTables(aot)) => {
                    for sub in aot.iter_mut() {
                        sub.set_position(Some(*next_pos));
                        *next_pos += 1;
                        sort_table_recursive(sub, config, next_pos);
                    }
                }
                _ => {}
            }
        }
        return;
    }

    for (_, item) in table.iter_mut() {
        match item {
            Item::Table(sub) => sort_table_recursive(sub, config, next_pos),
            Item::ArrayOfTables(aot) => {
                for sub in aot.iter_mut() {
                    sort_table_recursive(sub, config, next_pos);
                }
            }
            _ => {}
        }
    }
}

fn sort_value_recursive(val: &mut Value, config: &Config) {
    match val {
        Value::Array(arr) => {
            for elem in arr.iter_mut() {
                sort_value_recursive(elem, config);
            }
            if config.sort_arrays {
                sort_array(arr, config.sort_method);
            }
        }
        Value::InlineTable(tbl) => {
            for (_, v) in tbl.iter_mut() {
                sort_value_recursive(v, config);
            }
            if config.sort_inline_tables {
                sort_inline_table(tbl, config.sort_method);
            }
        }
        _ => {}
    }
}

fn sort_array(arr: &mut Array, method: SortMethod) {
    if arr.len() <= 1 {
        return;
    }

    let had_trailing_comma = arr.trailing_comma();
    let raw_trailing = arr.trailing().as_str().unwrap_or("").to_owned();
    let len = arr.len();

    let mut elem_inline_comments: Vec<Option<String>> = vec![None; len];
    let mut elem_leading_comments: Vec<Vec<String>> = vec![Vec::new(); len];

    for (i, elem) in arr.iter().enumerate() {
        let prefix = elem.decor().prefix().and_then(|r| r.as_str()).unwrap_or("");
        let (inline, leading) = split_decor_comments(prefix);
        if i > 0 && inline.is_some() {
            elem_inline_comments[i - 1] = inline;
        } else if let Some(c) = inline {
            elem_leading_comments[i].push(c);
        }
        elem_leading_comments[i].extend(leading);

        let suffix = elem.decor().suffix().and_then(|r| r.as_str()).unwrap_or("");
        if let Some(idx) = suffix.find('#') {
            elem_inline_comments[i] = Some(suffix[idx..].trim_end_matches([' ', '\t']).to_owned());
        }
    }

    let (last_inline, footer_comments) = split_decor_comments(&raw_trailing);
    if elem_inline_comments[len - 1].is_none() {
        elem_inline_comments[len - 1] = last_inline;
    }

    let mut items: Vec<(Value, Vec<String>, Option<String>)> = arr
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, elem)| {
            (
                elem,
                std::mem::take(&mut elem_leading_comments[i]),
                elem_inline_comments[i].take(),
            )
        })
        .collect();

    items.sort_by(|a, b| compare_value(&a.0, &b.0, method));

    let has_comments = items
        .iter()
        .any(|(_, leading, inline)| !leading.is_empty() || inline.is_some())
        || !footer_comments.is_empty();

    let mut sorted = Array::new();
    for (i, (mut elem, leading, inline)) in items.into_iter().enumerate() {
        if has_comments {
            let mut prefix = String::new();
            for line in &leading {
                prefix.push('\n');
                prefix.push_str(line);
            }
            prefix.push('\n');
            let suffix = match inline {
                Some(c) => format!(" {c}"),
                None => String::new(),
            };
            elem.decor_mut().set_prefix(prefix);
            elem.decor_mut().set_suffix(suffix);
        } else {
            elem.decor_mut().set_prefix(if i == 0 { "" } else { " " });
            elem.decor_mut().set_suffix("");
        }
        sorted.push_formatted(elem);
    }

    sorted.set_trailing_comma(had_trailing_comma);
    if !footer_comments.is_empty() {
        let mut trailing = String::new();
        for line in &footer_comments {
            trailing.push('\n');
            trailing.push_str(line);
        }
        trailing.push('\n');
        sorted.set_trailing(trailing);
    } else if has_comments || had_trailing_comma {
        sorted.set_trailing("\n");
    } else {
        sorted.set_trailing("");
    }

    *arr = sorted;
}

fn sort_inline_table(tbl: &mut InlineTable, method: SortMethod) {
    if tbl.len() <= 1 {
        return;
    }

    let had_trailing_comma = tbl.trailing_comma();
    let raw_trailing = tbl.trailing().as_str().unwrap_or("").to_owned();
    let len = tbl.len();

    let mut entry_inline_comments: Vec<Option<String>> = vec![None; len];
    let mut entry_leading_comments: Vec<Vec<String>> = vec![Vec::new(); len];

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

    for (i, (key, val)) in raw_entries.iter().enumerate() {
        let key_prefix = key
            .leaf_decor()
            .prefix()
            .and_then(|r| r.as_str())
            .unwrap_or("");
        let (inline, leading) = split_decor_comments(key_prefix);
        if i > 0 && inline.is_some() {
            entry_inline_comments[i - 1] = inline;
        } else if let Some(c) = inline {
            entry_leading_comments[i].push(c);
        }
        entry_leading_comments[i].extend(leading);

        let val_suffix = val.decor().suffix().and_then(|r| r.as_str()).unwrap_or("");
        if let Some(idx) = val_suffix.find('#') {
            entry_inline_comments[i] =
                Some(val_suffix[idx..].trim_end_matches([' ', '\t']).to_owned());
        }
    }

    let (last_inline, footer_comments) = split_decor_comments(&raw_trailing);
    if entry_inline_comments[len - 1].is_none() {
        entry_inline_comments[len - 1] = last_inline;
    }

    let mut items: Vec<(toml_edit::Key, Value, Vec<String>, Option<String>)> = raw_entries
        .into_iter()
        .enumerate()
        .map(|(i, (key, val))| {
            (
                key,
                val,
                std::mem::take(&mut entry_leading_comments[i]),
                entry_inline_comments[i].take(),
            )
        })
        .collect();

    items.sort_by(|a, b| compare_str(a.0.get(), b.0.get(), method));

    let has_comments = items
        .iter()
        .any(|(_, _, leading, inline)| !leading.is_empty() || inline.is_some())
        || !footer_comments.is_empty();

    let mut sorted = InlineTable::new();
    for (mut key, mut val, leading, inline) in items {
        if has_comments {
            let mut prefix = String::new();
            for line in &leading {
                prefix.push('\n');
                prefix.push_str(line);
            }
            prefix.push('\n');
            let suffix = match inline {
                Some(c) => format!(" {c}"),
                None => String::new(),
            };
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
    if !footer_comments.is_empty() {
        let mut trailing = String::new();
        for line in &footer_comments {
            trailing.push('\n');
            trailing.push_str(line);
        }
        trailing.push('\n');
        sorted.set_trailing(trailing);
    } else if has_comments || had_trailing_comma {
        sorted.set_trailing("\n");
    } else {
        sorted.set_trailing("");
    }

    *tbl = sorted;
}

/// Compare two TOML values using typed order when types match and falling back
/// to [`compare_str`] on formatted text for cross-type pairs.
pub(crate) fn compare_value(a: &Value, b: &Value, method: SortMethod) -> Ordering {
    match (a, b) {
        (Value::String(sa), Value::String(sb)) => compare_str(sa.value(), sb.value(), method),
        (Value::Integer(ia), Value::Integer(ib)) => ia.value().cmp(ib.value()),
        (Value::Float(fa), Value::Float(fb)) => fa.value().total_cmp(fb.value()),
        (Value::Boolean(bool_a), Value::Boolean(bool_b)) => bool_a.value().cmp(bool_b.value()),
        (Value::Datetime(da), Value::Datetime(db)) => {
            da.value().to_string().cmp(&db.value().to_string())
        }
        (Value::Array(aa), Value::Array(ab)) => {
            for (ea, eb) in aa.iter().zip(ab.iter()) {
                let ord = compare_value(ea, eb, method);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            aa.len().cmp(&ab.len())
        }
        _ => compare_str(&plain_value_text(a), &plain_value_text(b), method),
    }
}

fn plain_value_text(val: &Value) -> String {
    let mut cloned = val.clone();
    cloned.decor_mut().clear();
    cloned.to_string()
}
