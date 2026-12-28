use toml_edit::{Array, DocumentMut, InlineTable, Item, Key, Table, Value};

use crate::config::{Config, KeyQuote, PartialConfig, QuoteConfig, QuoteStyle};
use crate::directives::{DisableMask, DocumentDirectives, FormatterOption, ScopeStep};

pub(crate) fn normalize_quotes(
    doc: &mut DocumentMut,
    config: &Config,
    directives: &DocumentDirectives,
) {
    let any_directive_quote = directives.doc.quote_keys.is_some()
        || directives.doc.quote_style.is_some()
        || directives
            .tables
            .values()
            .any(|d| d.quote_keys.is_some() || d.quote_style.is_some())
        || directives
            .entries
            .values()
            .any(|d| d.quote_keys.is_some() || d.quote_style.is_some());

    if config.quote.keys == KeyQuote::Preserve
        && config.quote.style == QuoteStyle::Preserve
        && !any_directive_quote
    {
        return;
    }
    let mut path = Vec::new();
    normalize_table(doc.as_table_mut(), config, directives, &mut path);
}

fn effective_quote(
    base: QuoteConfig,
    cli: &PartialConfig,
    dir: &crate::directives::Directive,
    mask: DisableMask,
) -> QuoteConfig {
    let keys = if mask.contains(FormatterOption::QuoteKeys) {
        KeyQuote::Preserve
    } else {
        cli.quote_keys
            .unwrap_or(dir.quote_keys.unwrap_or(base.keys))
    };
    let style = if mask.contains(FormatterOption::QuoteStyle) {
        QuoteStyle::Preserve
    } else {
        cli.quote_style
            .unwrap_or(dir.quote_style.unwrap_or(base.style))
    };
    QuoteConfig { keys, style }
}

fn normalize_table(
    table: &mut Table,
    config: &Config,
    directives: &DocumentDirectives,
    path: &mut Vec<ScopeStep>,
) {
    let keys: Vec<String> = table.iter().map(|(k, _)| k.to_owned()).collect();
    for key_str in keys {
        path.push(ScopeStep::Key(key_str.clone()));
        let mask = directives.disabled_options(path);
        if mask.is_all() {
            path.pop();
            continue;
        }
        let key_quote = match table.get(&key_str) {
            Some(Item::Value(_)) => {
                let dir = directives.effective_entry_directive(path);
                effective_quote(config.quote, &config.cli_overrides, &dir, mask)
            }
            Some(Item::ArrayOfTables(_)) => {
                let dir = directives.effective_aot_directive(path);
                effective_quote(config.quote, &config.cli_overrides, &dir, mask)
            }
            _ => {
                let dir = directives.effective_table_directive(path);
                effective_quote(config.quote, &config.cli_overrides, &dir, mask)
            }
        };

        if let Some(item) = table.get_mut(&key_str) {
            match item {
                Item::Value(val) => {
                    if key_quote.style != QuoteStyle::Preserve
                        || key_quote.keys != KeyQuote::Preserve
                    {
                        normalize_value(val, key_quote);
                    }
                }
                Item::Table(sub) => {
                    normalize_table(sub, config, directives, path);
                }
                Item::ArrayOfTables(aot) => {
                    for (idx, sub) in aot.iter_mut().enumerate() {
                        path.push(ScopeStep::Index(idx));
                        if !directives.is_all_disabled(path) {
                            normalize_table(sub, config, directives, path);
                        }
                        path.pop();
                    }
                }
                Item::None => {}
            }
        }
        if (key_quote.keys != KeyQuote::Preserve || key_quote.style != QuoteStyle::Preserve)
            && let Some(new_key) = table
                .key(&key_str)
                .and_then(|k| rewritten_key(k, key_quote))
            && let Some(item) = table.get_mut(&key_str)
        {
            let old_item = std::mem::replace(item, Item::None);
            table.insert_formatted(&new_key, old_item);
        }
        path.pop();
    }
}

fn normalize_value(val: &mut Value, quote: QuoteConfig) {
    match val {
        Value::Array(arr) => normalize_array(arr, quote),
        Value::InlineTable(tbl) => normalize_inline_table(tbl, quote),
        Value::String(s) => {
            let repr = s.display_repr();
            let new_repr = if repr.starts_with("\"\"\"") || repr.starts_with("'''") {
                normalize_multiline_quote(s.value(), repr.as_ref(), quote.style)
            } else {
                normalize_single_line_quote(s.value(), repr.as_ref(), quote.style)
            };
            if let Some(new_repr) = new_repr
                && new_repr != repr.as_ref()
            {
                let parsed: Value = new_repr
                    .parse()
                    .expect("normalized string repr must be valid TOML");
                if let Value::String(mut formatted) = parsed {
                    *formatted.decor_mut() = s.decor().clone();
                    *val = Value::String(formatted);
                }
            }
        }
        _ => {}
    }
}

fn normalize_array(arr: &mut Array, quote: QuoteConfig) {
    for elem in arr.iter_mut() {
        normalize_value(elem, quote);
    }
}

fn normalize_inline_table(tbl: &mut InlineTable, quote: QuoteConfig) {
    let keys: Vec<String> = tbl.iter().map(|(k, _)| k.to_owned()).collect();
    for key_str in keys {
        if let Some(val) = tbl.get_mut(&key_str) {
            normalize_value(val, quote);
        }
        if let Some(new_key) = tbl.key(&key_str).and_then(|k| rewritten_key(k, quote))
            && let Some(val) = tbl.get_mut(&key_str)
        {
            let old_val = std::mem::replace(val, Value::from(false));
            tbl.insert_formatted(&new_key, old_val);
        }
    }
}

fn rewritten_key(key: &Key, quote: QuoteConfig) -> Option<Key> {
    let decoded = key.get();
    let repr = key.display_repr();
    let is_quoted = repr.starts_with('"') || repr.starts_with('\'');
    if !is_quoted {
        return None;
    }

    let is_bare_safe = is_bare_key_safe(decoded);
    let new_repr = if quote.keys == KeyQuote::Remove && is_bare_safe {
        decoded.to_owned()
    } else if !is_bare_safe {
        normalize_single_line_quote(decoded, repr.as_ref(), quote.style)?
    } else {
        return None;
    };

    if new_repr == repr.as_ref() {
        return None;
    }

    let mut new_key: Key = new_repr
        .parse()
        .expect("normalized key repr must be valid TOML");
    *new_key.leaf_decor_mut() = key.leaf_decor().clone();
    *new_key.dotted_decor_mut() = key.dotted_decor().clone();
    Some(new_key)
}

fn normalize_single_line_quote(decoded: &str, repr: &str, style: QuoteStyle) -> Option<String> {
    match style {
        QuoteStyle::Preserve => None,
        QuoteStyle::Double => {
            if repr.starts_with('"') {
                return None;
            }
            Some(encode_basic_single_line(decoded))
        }
        QuoteStyle::Single => {
            if repr.starts_with('\'') || !can_use_literal_single_line(decoded) {
                return None;
            }
            Some(format!("'{decoded}'"))
        }
    }
}

fn normalize_multiline_quote(decoded: &str, repr: &str, style: QuoteStyle) -> Option<String> {
    match style {
        QuoteStyle::Preserve => None,
        QuoteStyle::Double => {
            if repr.starts_with("\"\"\"") {
                return None;
            }
            let leading_nl = repr.starts_with("'''\n") || decoded.starts_with('\n');
            Some(encode_basic_multiline(decoded, leading_nl))
        }
        QuoteStyle::Single => {
            if repr.starts_with("'''")
                || !can_use_literal_multiline(decoded)
                || has_line_ending_backslash(repr)
            {
                return None;
            }
            let leading_nl = repr.starts_with("\"\"\"\n") || decoded.starts_with('\n');
            let mut out = String::with_capacity(decoded.len() + 7);
            out.push_str("'''");
            if leading_nl {
                out.push('\n');
            }
            out.push_str(decoded);
            out.push_str("'''");
            Some(out)
        }
    }
}

fn can_use_literal_multiline(s: &str) -> bool {
    !s.contains("'''") && !s.ends_with('\'') && !s.chars().any(|c| c != '\n' && c.is_control())
}

fn has_line_ending_backslash(repr: &str) -> bool {
    let body = repr
        .strip_prefix("\"\"\"")
        .and_then(|s| s.strip_suffix("\"\"\""))
        .unwrap_or(repr);
    let mut chars = body.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\n' | '\r' | ' ' | '\t') => return true,
                Some(_) => {}
                None => return false,
            }
        }
    }
    false
}

fn encode_basic_multiline(decoded: &str, leading_newline: bool) -> String {
    let mut out = String::with_capacity(decoded.len() + 7);
    out.push_str("\"\"\"");
    if leading_newline {
        out.push('\n');
    }
    let mut quote_run = 0usize;
    let mut chars = decoded.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if quote_run == 2 || chars.peek().is_none() {
                    out.push_str("\\\"");
                    quote_run = 0;
                } else {
                    out.push('"');
                    quote_run += 1;
                }
            }
            '\n' => {
                out.push('\n');
                quote_run = 0;
            }
            c => {
                push_basic_escaped_char(&mut out, c, false);
                quote_run = 0;
            }
        }
    }
    out.push_str("\"\"\"");
    out
}

fn can_use_literal_single_line(s: &str) -> bool {
    !s.chars().any(|c| c == '\'' || c.is_control())
}

fn encode_basic_single_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        push_basic_escaped_char(&mut out, ch, true);
    }
    out.push('"');
    out
}

fn push_basic_escaped_char(out: &mut String, ch: char, escape_quote: bool) {
    match ch {
        '"' if escape_quote => out.push_str("\\\""),
        '\\' => out.push_str("\\\\"),
        '\x08' => out.push_str("\\b"),
        '\t' => out.push_str("\\t"),
        '\n' => out.push_str("\\n"),
        '\x0c' => out.push_str("\\f"),
        '\r' => out.push_str("\\r"),
        c if c.is_control() => {
            let code = c as u32;
            if code <= 0xFFFF {
                out.push_str(&format!("\\u{code:04X}"));
            } else {
                out.push_str(&format!("\\U{code:08X}"));
            }
        }
        c => out.push(c),
    }
}

fn is_bare_key_safe(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
