use std::cmp::Ordering;

use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, Value};

use crate::config::{Config, SortMethod, SortOrder};
use crate::directives::{DocumentDirectives, ScopeStep, is_doc_directive_line};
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
/// `sort_inline_tables`) to `doc`, honoring **Comment Directives** and explicit CLI flags.
pub(crate) fn sort_document(
    doc: &mut DocumentMut,
    config: &Config,
    directives: &DocumentDirectives,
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
        &mut path,
        &mut next_pos,
    );
}

fn sort_table_recursive(
    table: &mut Table,
    config: &Config,
    directives: &DocumentDirectives,
    path: &mut Vec<ScopeStep>,
    next_pos: &mut isize,
) {
    let cli = &config.cli_overrides;
    let dir = directives.effective_table_directive(path);
    let disabled = dir.disabled == Some(true);

    let effective_sort_keys = if let Some(cli_val) = cli.sort_keys {
        cli_val
    } else if disabled {
        false
    } else if dir.table_keys_order.is_some() {
        true
    } else {
        config.sort_keys
    };
    let effective_keys_order = dir.table_keys_order.unwrap_or(SortOrder::Ascending);
    let effective_method = cli
        .sort_method
        .or(dir.sort_method)
        .unwrap_or(config.sort_method);
    let effective_sort_tables = if let Some(cli_val) = cli.sort_tables {
        cli_val
    } else if disabled {
        false
    } else {
        config.sort_tables
    };
    let effective_sort_arrays = if let Some(cli_val) = cli.sort_arrays {
        cli_val
    } else if disabled {
        false
    } else {
        config.sort_arrays
    };
    let effective_sort_inline_tables = if let Some(cli_val) = cli.sort_inline_tables {
        cli_val
    } else if disabled {
        false
    } else {
        config.sort_inline_tables
    };

    if effective_sort_keys {
        let root_doc_prefix = if path.is_empty() {
            detach_root_doc_directive_prefix(table)
        } else {
            None
        };
        table.sort_values_by(|k1, _, k2, _| {
            let ord = compare_str(k1.get(), k2.get(), effective_method);
            match effective_keys_order {
                SortOrder::Ascending => ord,
                SortOrder::Descending => ord.reverse(),
            }
        });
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
        let entry_dir = directives.effective_entry_directive(path);
        let entry_disabled = entry_dir.disabled == Some(true);
        let entry_method = cli
            .sort_method
            .or(entry_dir.sort_method)
            .unwrap_or(effective_method);
        let entry_sort_arrays = if let Some(cli_val) = cli.sort_arrays {
            cli_val
        } else if entry_disabled {
            false
        } else {
            effective_sort_arrays
        };
        let entry_sort_inline = if let Some(cli_val) = cli.sort_inline_tables {
            cli_val
        } else if entry_disabled {
            false
        } else if entry_dir.table_keys_order.is_some() {
            true
        } else {
            effective_sort_inline_tables
        };
        let entry_inline_order = entry_dir.table_keys_order.unwrap_or(SortOrder::Ascending);

        if (entry_sort_arrays || entry_sort_inline)
            && let Some(Item::Value(val)) = table.get_mut(&key_str)
        {
            sort_value_recursive(
                val,
                entry_sort_arrays,
                entry_sort_inline,
                entry_inline_order,
                entry_method,
            );
        }
        path.pop();
    }

    if effective_sort_tables {
        let mut child_keys: Vec<String> = table
            .iter()
            .filter_map(|(k, item)| match item {
                Item::Table(sub) if !sub.is_dotted() => Some(k.to_owned()),
                Item::ArrayOfTables(_) => Some(k.to_owned()),
                _ => None,
            })
            .collect();
        child_keys.sort_by(|a, b| compare_str(a, b, effective_method));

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
                sort_table_recursive(sub, config, directives, path, next_pos);
            }
            path.pop();
        }

        for key in child_keys {
            path.push(ScopeStep::Key(key.clone()));
            match table.get_mut(&key) {
                Some(Item::Table(sub)) => {
                    sub.set_position(Some(*next_pos));
                    *next_pos += 1;
                    sort_table_recursive(sub, config, directives, path, next_pos);
                }
                Some(Item::ArrayOfTables(aot)) => {
                    for (idx, sub) in aot.iter_mut().enumerate() {
                        path.push(ScopeStep::Index(idx));
                        sub.set_position(Some(*next_pos));
                        *next_pos += 1;
                        sort_table_recursive(sub, config, directives, path, next_pos);
                        path.pop();
                    }
                }
                _ => {}
            }
            path.pop();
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
        path.push(ScopeStep::Key(key.clone()));
        match table.get_mut(&key) {
            Some(Item::Table(sub)) => {
                sort_table_recursive(sub, config, directives, path, next_pos);
            }
            Some(Item::ArrayOfTables(aot)) => {
                for (idx, sub) in aot.iter_mut().enumerate() {
                    path.push(ScopeStep::Index(idx));
                    sort_table_recursive(sub, config, directives, path, next_pos);
                    path.pop();
                }
            }
            _ => {}
        }
        path.pop();
    }
}

fn sort_value_recursive(
    val: &mut Value,
    sort_arrays_enabled: bool,
    sort_inline_enabled: bool,
    inline_order: SortOrder,
    method: SortMethod,
) {
    match val {
        Value::Array(arr) => {
            for elem in arr.iter_mut() {
                sort_value_recursive(
                    elem,
                    sort_arrays_enabled,
                    sort_inline_enabled,
                    inline_order,
                    method,
                );
            }
            if sort_arrays_enabled {
                sort_array(arr, method);
            }
        }
        Value::InlineTable(tbl) => {
            for (_, v) in tbl.iter_mut() {
                sort_value_recursive(
                    v,
                    sort_arrays_enabled,
                    sort_inline_enabled,
                    inline_order,
                    method,
                );
            }
            if sort_inline_enabled {
                sort_inline_table(tbl, inline_order, method);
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

fn sort_inline_table(tbl: &mut InlineTable, order: SortOrder, method: SortMethod) {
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

    items.sort_by(|a, b| {
        let ord = compare_str(a.0.get(), b.0.get(), method);
        match order {
            SortOrder::Ascending => ord,
            SortOrder::Descending => ord.reverse(),
        }
    });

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
    let lines: Vec<&str> = raw.split_inclusive('\n').collect();
    let last_doc_idx = lines
        .iter()
        .rposition(|line| is_doc_directive_line(line.trim_start()))?;
    let mut split_at = last_doc_idx + 1;
    while split_at < lines.len() && lines[split_at].trim().is_empty() {
        split_at += 1;
    }
    let stationary: String = lines[..split_at].concat();
    let remainder: String = lines[split_at..].concat();
    key_mut.leaf_decor_mut().set_prefix(remainder);
    Some(stationary)
}

fn reattach_root_doc_directive_prefix(table: &mut Table, prefix: &str) {
    let Some(first_path) = first_leaf_key_path(table) else {
        return;
    };
    if let Some(mut key_mut) = get_leaf_key_mut(table, &first_path) {
        let existing = key_mut
            .leaf_decor()
            .prefix()
            .and_then(|r| r.as_str())
            .unwrap_or("")
            .to_owned();
        let mut combined = prefix.to_owned();
        if !combined.ends_with('\n') {
            combined.push('\n');
        }
        combined.push_str(&existing);
        key_mut.leaf_decor_mut().set_prefix(combined);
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
