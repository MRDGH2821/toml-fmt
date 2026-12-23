use std::collections::HashMap;

use toml_edit::{DocumentMut, Item, Table, Value};

use crate::config::{
    Config, KeyQuote, PartialConfig, QuoteConfig, QuoteStyle, SortMethod, SortOrder, parse_key_path,
};
use crate::format::FileContext;

/// A path segment uniquely addressing a table, entry, or array-of-tables group.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum ScopeStep {
    Key(String),
    Index(usize),
}

/// Parsed settings from one or more `#:toml-fmt` / `# toml-fmt:` **Comment Directives**.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Directive {
    pub array_tables_order: Option<SortOrder>,
    pub table_keys_order: Option<SortOrder>,
    pub sort_method: Option<SortMethod>,
    pub table_depth: Option<usize>,
    pub expand_tables: Option<Vec<String>>,
    pub collapse_tables: Option<Vec<String>>,
    pub quote_keys: Option<KeyQuote>,
    pub quote_style: Option<QuoteStyle>,
    pub disabled: Option<bool>,
}

impl Directive {
    pub(crate) fn merge_from(&mut self, other: &Directive) {
        if other.array_tables_order.is_some() {
            self.array_tables_order = other.array_tables_order;
        }
        if other.table_keys_order.is_some() {
            self.table_keys_order = other.table_keys_order;
        }
        if other.sort_method.is_some() {
            self.sort_method = other.sort_method;
        }
        if other.table_depth.is_some() {
            self.table_depth = other.table_depth;
        }
        if other.expand_tables.is_some() {
            self.expand_tables = other.expand_tables.clone();
        }
        if other.collapse_tables.is_some() {
            self.collapse_tables = other.collapse_tables.clone();
        }
        if other.quote_keys.is_some() {
            self.quote_keys = other.quote_keys;
        }
        if other.quote_style.is_some() {
            self.quote_style = other.quote_style;
        }
        if other.disabled.is_some() {
            self.disabled = other.disabled;
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        *self == Directive::default()
    }
}

/// All validated **Comment Directives** extracted from a document prior to reshaping.
#[derive(Debug, Clone, Default)]
pub(crate) struct DocumentDirectives {
    pub doc: Directive,
    pub tables: HashMap<Vec<ScopeStep>, Directive>,
    pub entries: HashMap<Vec<ScopeStep>, Directive>,
    pub aot_groups: HashMap<Vec<ScopeStep>, Directive>,
}

impl DocumentDirectives {
    pub(crate) fn is_doc_fully_disabled(&self, config: &Config) -> bool {
        self.doc.disabled == Some(true) && !has_any_cli_override(&config.cli_overrides)
    }

    pub(crate) fn effective_doc_config(&self, config: &Config) -> Config {
        let mut effective = config.clone();
        let cli = &config.cli_overrides;

        if self.doc.disabled == Some(true) {
            effective.table_depth = cli.table_depth;
            effective.expand_tables = cli.expand_tables.clone().unwrap_or_default();
            effective.collapse_tables = cli.collapse_tables.clone().unwrap_or_default();
            effective.quote = QuoteConfig {
                keys: cli.quote_keys.unwrap_or(KeyQuote::Preserve),
                style: cli.quote_style.unwrap_or(QuoteStyle::Preserve),
            };
            effective.align_entries = cli.align_entries.unwrap_or(false);
            effective.align_comments = cli.align_comments.unwrap_or(false);
            effective.trim_trailing_whitespace = cli.trim_trailing_whitespace.unwrap_or(false);
            effective.sort_keys = cli.sort_keys.unwrap_or(false);
            effective.sort_tables = cli.sort_tables.unwrap_or(false);
            effective.sort_arrays = cli.sort_arrays.unwrap_or(false);
            effective.sort_inline_tables = cli.sort_inline_tables.unwrap_or(false);
            effective.sort.array_of_tables.clear();
            return effective;
        }

        if let Some(depth) = self.doc.table_depth
            && cli.table_depth.is_none()
        {
            effective.table_depth = Some(depth);
        }
        if let Some(ref expand) = self.doc.expand_tables
            && cli.expand_tables.is_none()
        {
            effective.expand_tables = expand.clone();
        }
        if let Some(ref collapse) = self.doc.collapse_tables
            && cli.collapse_tables.is_none()
        {
            effective.collapse_tables = collapse.clone();
        }
        if let Some(method) = self.doc.sort_method
            && cli.sort_method.is_none()
        {
            effective.sort_method = method;
        }
        if let Some(qk) = self.doc.quote_keys
            && cli.quote_keys.is_none()
        {
            effective.quote.keys = qk;
        }
        if let Some(qs) = self.doc.quote_style
            && cli.quote_style.is_none()
        {
            effective.quote.style = qs;
        }
        if self.doc.table_keys_order.is_some() && cli.sort_keys.is_none() {
            effective.sort_keys = true;
        }

        effective
    }

    /// Merge document directive and all ancestor/self table directives along `path`.
    pub(crate) fn effective_table_directive(&self, path: &[ScopeStep]) -> Directive {
        let mut out = self.doc.clone();
        for len in 1..=path.len() {
            let prefix = &path[..len];
            if matches!(prefix.last(), Some(ScopeStep::Key(_)))
                && let Some(d) = self.aot_groups.get(prefix)
            {
                out.merge_from(d);
            }
            if let Some(d) = self.tables.get(prefix) {
                out.merge_from(d);
            }
        }
        out
    }

    /// Merge document, ancestor/self table, and direct entry directives along `path`.
    pub(crate) fn effective_entry_directive(&self, path: &[ScopeStep]) -> Directive {
        let mut out = if path.len() > 1 {
            self.effective_table_directive(&path[..path.len() - 1])
        } else {
            self.doc.clone()
        };
        if let Some(d) = self.entries.get(path) {
            out.merge_from(d);
        }
        out
    }

    /// Return the directive scoped to an array-of-tables group at `path` (merging
    /// doc directive, ancestor table directives, and the group's own directive).
    pub(crate) fn effective_aot_directive(&self, path: &[ScopeStep]) -> Directive {
        let mut out = if path.len() > 1 {
            self.effective_table_directive(&path[..path.len() - 1])
        } else {
            self.doc.clone()
        };
        if let Some(d) = self.aot_groups.get(path) {
            out.merge_from(d);
        }
        out
    }
}

pub(crate) fn has_any_cli_override(cli: &PartialConfig) -> bool {
    *cli != PartialConfig::default()
}

/// Return true if a trimmed comment line is a `#:toml-fmt` document directive.
pub(crate) fn is_doc_directive_line(trimmed: &str) -> bool {
    trimmed
        .strip_prefix("#:toml-fmt")
        .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
}

/// Return true if a trimmed comment line is a `# toml-fmt:` value/header directive.
pub(crate) fn is_value_directive_line(trimmed: &str) -> bool {
    let Some(after_hash) = trimmed.strip_prefix('#') else {
        return false;
    };
    let rest = after_hash.trim_start_matches([' ', '\t']);
    rest.starts_with("toml-fmt:")
}

/// Parse and validate all document-level (`#:toml-fmt`) and inline (`# toml-fmt:`)
/// directives from `normalized` and `doc`.
pub(crate) fn parse_directives(
    normalized: &str,
    doc: &DocumentMut,
    file_context: &FileContext,
) -> Result<DocumentDirectives, String> {
    let mut out = DocumentDirectives::default();

    // 1. Scan raw source outside strings to validate every directive line and collect `#:toml-fmt`.
    for comment in scan_comments(normalized) {
        if let Some(after) = comment.text.strip_prefix("#:toml-fmt") {
            if !after.is_empty() && !after.starts_with([' ', '\t']) {
                continue;
            }
            if !comment.before_any_content {
                return Err(directive_error(
                    file_context,
                    comment.line_no,
                    "document directive '#:toml-fmt' must appear in the leading comment block before any TOML content",
                ));
            }
            let body = after.trim();
            if body.is_empty() {
                return Err(directive_error(
                    file_context,
                    comment.line_no,
                    "empty document directive '#:toml-fmt'",
                ));
            }
            let parsed = parse_directive_body(body)
                .map_err(|msg| directive_error(file_context, comment.line_no, &msg))?;
            out.doc.merge_from(&parsed);
        } else if is_value_directive_line(comment.text) {
            let body = value_directive_body(comment.text).unwrap_or("");
            if body.is_empty() {
                return Err(directive_error(
                    file_context,
                    comment.line_no,
                    "empty comment directive '# toml-fmt:'",
                ));
            }
            parse_directive_body(body)
                .map_err(|msg| directive_error(file_context, comment.line_no, &msg))?;
        }
    }

    // 2. Collect attached `# toml-fmt:` directives from the parsed AST prior to reshaping.
    let mut path = Vec::new();
    collect_ast_directives(doc.as_table(), &mut path, &mut out);

    Ok(out)
}

fn value_directive_body(trimmed: &str) -> Option<&str> {
    let after_hash = trimmed.strip_prefix('#')?;
    let rest = after_hash.trim_start_matches([' ', '\t']);
    let after_tag = rest.strip_prefix("toml-fmt:")?;
    Some(after_tag.trim())
}

fn directive_error(file_context: &FileContext, line_no: usize, msg: &str) -> String {
    match &file_context.path {
        Some(path) => format!("{}:{line_no}: {msg}", path.display()),
        None => format!("line {line_no}: {msg}"),
    }
}

fn collect_ast_directives(table: &Table, path: &mut Vec<ScopeStep>, out: &mut DocumentDirectives) {
    for (key_str, item) in table.iter() {
        path.push(ScopeStep::Key(key_str.to_owned()));
        match item {
            Item::Table(sub) => {
                if !sub.is_dotted()
                    && let Some(raw) = sub.decor().prefix().and_then(|r| r.as_str())
                {
                    let dir = parse_attached_directives(raw);
                    if !dir.is_empty() {
                        register_reshape_path_hints(&dir, out);
                        out.tables.entry(path.clone()).or_default().merge_from(&dir);
                    }
                }
                if sub.is_dotted()
                    && let Some(k) = table.key(key_str)
                {
                    let mut dir = Directive::default();
                    if let Some(raw) = k.leaf_decor().prefix().and_then(|r| r.as_str()) {
                        dir.merge_from(&parse_attached_directives(raw));
                    }
                    if let Some(raw) = k.dotted_decor().prefix().and_then(|r| r.as_str()) {
                        dir.merge_from(&parse_attached_directives(raw));
                    }
                    if !dir.is_empty() {
                        register_reshape_path_hints(&dir, out);
                        out.tables.entry(path.clone()).or_default().merge_from(&dir);
                    }
                }
                collect_ast_directives(sub, path, out);
            }
            Item::ArrayOfTables(aot) => {
                for (idx, sub) in aot.iter().enumerate() {
                    if let Some(raw) = sub.decor().prefix().and_then(|r| r.as_str()) {
                        let dir = parse_attached_directives(raw);
                        if !dir.is_empty() {
                            if idx == 0 {
                                out.aot_groups
                                    .entry(path.clone())
                                    .or_default()
                                    .merge_from(&dir);
                            } else {
                                let mut elem_path = path.clone();
                                elem_path.push(ScopeStep::Index(idx));
                                out.tables.entry(elem_path).or_default().merge_from(&dir);
                            }
                        }
                    }
                    path.push(ScopeStep::Index(idx));
                    collect_ast_directives(sub, path, out);
                    path.pop();
                }
            }
            Item::Value(_) => {
                if let Some(k) = table.key(key_str) {
                    let mut dir = Directive::default();
                    if let Some(raw) = k.leaf_decor().prefix().and_then(|r| r.as_str()) {
                        dir.merge_from(&parse_attached_directives(raw));
                    }
                    if let Some(raw) = k.dotted_decor().prefix().and_then(|r| r.as_str()) {
                        dir.merge_from(&parse_attached_directives(raw));
                    }
                    if !dir.is_empty() {
                        register_reshape_path_hints(&dir, out);
                        out.entries
                            .entry(path.clone())
                            .or_default()
                            .merge_from(&dir);
                    }
                }
            }
            Item::None => {}
        }
        path.pop();
    }
}

/// Register explicit `expand_tables` / `collapse_tables` paths from an inline directive
/// onto the named target table paths so directives attached to a dotted entry or parent
/// table reliably reach `reshape_document`.
fn register_reshape_path_hints(dir: &Directive, out: &mut DocumentDirectives) {
    if let Some(ref list) = dir.expand_tables {
        for raw in list {
            if let Ok(segments) = parse_key_path(raw) {
                let target: Vec<ScopeStep> = segments.into_iter().map(ScopeStep::Key).collect();
                let entry = out.tables.entry(target).or_default();
                entry
                    .expand_tables
                    .get_or_insert_with(Vec::new)
                    .push(raw.clone());
            }
        }
    }
    if let Some(ref list) = dir.collapse_tables {
        for raw in list {
            if let Ok(segments) = parse_key_path(raw) {
                let target: Vec<ScopeStep> = segments.into_iter().map(ScopeStep::Key).collect();
                let entry = out.tables.entry(target).or_default();
                entry
                    .collapse_tables
                    .get_or_insert_with(Vec::new)
                    .push(raw.clone());
            }
        }
    }
}

/// Extract `# toml-fmt:` directives from the contiguous comment block immediately
/// preceding a TOML node (i.e. after the last blank line in `raw_prefix`).
fn parse_attached_directives(raw_prefix: &str) -> Directive {
    let mut lines: Vec<&str> = Vec::new();
    for line in raw_prefix.lines().rev() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if trimmed.starts_with('#') {
            lines.push(trimmed);
        } else {
            break;
        }
    }
    lines.reverse();

    let mut combined = Directive::default();
    for line in lines {
        if let Some(body) = value_directive_body(line)
            && !body.is_empty()
            && let Ok(parsed) = parse_directive_body(body)
        {
            combined.merge_from(&parsed);
        }
    }
    combined
}

/// Parse the key-value payload of a single directive line as a TOML inline table body.
fn parse_directive_body(body: &str) -> Result<Directive, String> {
    let wrapped = format!("__d = {{ {body} }}");
    let doc: DocumentMut = wrapped
        .parse()
        .map_err(|err| format!("invalid directive syntax '{body}': {err}"))?;

    let table = doc
        .get("__d")
        .and_then(Item::as_value)
        .and_then(Value::as_inline_table)
        .ok_or_else(|| format!("invalid directive syntax '{body}'"))?;

    let mut dir = Directive::default();

    for (key, value) in table.iter() {
        match key {
            "array_tables_order" => {
                dir.array_tables_order = Some(parse_sort_order(key, value)?);
            }
            "table_keys_order" => {
                dir.table_keys_order = Some(parse_sort_order(key, value)?);
            }
            "sort_method" | "method" => {
                dir.sort_method = Some(parse_sort_method(key, value)?);
            }
            "table_depth" => {
                dir.table_depth = Some(parse_non_negative_usize(key, value)?);
            }
            "expand_tables" => {
                dir.expand_tables = Some(parse_key_path_list(key, value)?);
            }
            "collapse_tables" => {
                dir.collapse_tables = Some(parse_key_path_list(key, value)?);
            }
            "quote" => {
                let quote_tbl = value.as_inline_table().ok_or_else(|| {
                    "invalid value for directive 'quote': expected a table".to_owned()
                })?;
                for (sub_key, sub_val) in quote_tbl.iter() {
                    let full_key = format!("quote.{sub_key}");
                    match sub_key {
                        "keys" => {
                            let s = expect_str(&full_key, sub_val)?;
                            dir.quote_keys = Some(match s {
                                "preserve" => KeyQuote::Preserve,
                                "remove" => KeyQuote::Remove,
                                other => {
                                    return Err(format!(
                                        "invalid value for directive '{full_key}': expected \"preserve\" or \"remove\", got \"{other}\""
                                    ));
                                }
                            });
                        }
                        "style" => {
                            let s = expect_str(&full_key, sub_val)?;
                            dir.quote_style = Some(match s {
                                "preserve" => QuoteStyle::Preserve,
                                "double" => QuoteStyle::Double,
                                "single" => QuoteStyle::Single,
                                other => {
                                    return Err(format!(
                                        "invalid value for directive '{full_key}': expected \"preserve\", \"double\", or \"single\", got \"{other}\""
                                    ));
                                }
                            });
                        }
                        _ => {
                            return Err(format!("unknown directive key '{full_key}'"));
                        }
                    }
                }
            }
            "disabled" => {
                let b = value.as_bool().ok_or_else(|| {
                    "invalid value for directive 'disabled': expected a boolean".to_owned()
                })?;
                dir.disabled = Some(b);
            }
            other => {
                return Err(format!("unknown directive key '{other}'"));
            }
        }
    }

    Ok(dir)
}

fn expect_str<'a>(key: &str, value: &'a Value) -> Result<&'a str, String> {
    match value {
        Value::String(s) => Ok(s.value().as_str()),
        _ => Err(format!(
            "invalid value for directive '{key}': expected a string"
        )),
    }
}

fn parse_sort_order(key: &str, value: &Value) -> Result<SortOrder, String> {
    match expect_str(key, value)? {
        "ascending" => Ok(SortOrder::Ascending),
        "descending" => Ok(SortOrder::Descending),
        other => Err(format!(
            "invalid value for directive '{key}': expected \"ascending\" or \"descending\", got \"{other}\""
        )),
    }
}

fn parse_sort_method(key: &str, value: &Value) -> Result<SortMethod, String> {
    match expect_str(key, value)? {
        "lexicographic" => Ok(SortMethod::Lexicographic),
        "version_sort" => Ok(SortMethod::VersionSort),
        other => Err(format!(
            "invalid value for directive '{key}': expected \"lexicographic\" or \"version_sort\", got \"{other}\""
        )),
    }
}

fn parse_non_negative_usize(key: &str, value: &Value) -> Result<usize, String> {
    let Some(n) = value.as_integer() else {
        return Err(format!(
            "invalid value for directive '{key}': expected a non-negative integer"
        ));
    };
    if n < 0 {
        return Err(format!(
            "invalid value for directive '{key}': expected a non-negative integer, got {n}"
        ));
    }
    usize::try_from(n)
        .map_err(|_| format!("invalid value for directive '{key}': integer {n} is out of range"))
}

fn parse_key_path_list(key: &str, value: &Value) -> Result<Vec<String>, String> {
    let Some(arr) = value.as_array() else {
        return Err(format!(
            "invalid value for directive '{key}': expected an array of TOML key paths"
        ));
    };
    let mut paths = Vec::with_capacity(arr.len());
    for elem in arr.iter() {
        let Some(raw) = elem.as_str() else {
            return Err(format!(
                "invalid value for directive '{key}': expected an array of TOML key paths"
            ));
        };
        parse_key_path(raw).map_err(|msg| format!("invalid value for directive '{key}': {msg}"))?;
        paths.push(raw.to_owned());
    }
    Ok(paths)
}

struct ScannedComment<'a> {
    line_no: usize,
    text: &'a str,
    before_any_content: bool,
}

/// Scan all `# ...` comments outside TOML string literals, tracking whether any
/// non-comment, non-whitespace TOML token has appeared earlier in the input.
fn scan_comments(input: &str) -> Vec<ScannedComment<'_>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Normal,
        Basic,
        MultilineBasic,
        Literal,
        MultilineLiteral,
    }

    let bytes = input.as_bytes();
    let mut i = 0usize;
    let mut line_no = 1usize;
    let mut state = State::Normal;
    let mut saw_content = false;
    let mut comments = Vec::new();

    while i < bytes.len() {
        match state {
            State::Normal => match bytes[i] {
                b' ' | b'\t' | b'\r' => i += 1,
                b'\n' => {
                    line_no += 1;
                    i += 1;
                }
                b'#' => {
                    let start = i;
                    while i < bytes.len() && bytes[i] != b'\n' {
                        i += 1;
                    }
                    let text = input[start..i].trim_end_matches('\r');
                    comments.push(ScannedComment {
                        line_no,
                        text,
                        before_any_content: !saw_content,
                    });
                }
                b'"' => {
                    saw_content = true;
                    if bytes[i..].starts_with(b"\"\"\"") {
                        state = State::MultilineBasic;
                        i += 3;
                    } else {
                        state = State::Basic;
                        i += 1;
                    }
                }
                b'\'' => {
                    saw_content = true;
                    if bytes[i..].starts_with(b"'''") {
                        state = State::MultilineLiteral;
                        i += 3;
                    } else {
                        state = State::Literal;
                        i += 1;
                    }
                }
                _ => {
                    saw_content = true;
                    i += 1;
                }
            },
            State::Basic => match bytes[i] {
                b'\\' => {
                    if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                        line_no += 1;
                    }
                    i += 2.min(bytes.len() - i);
                }
                b'"' => {
                    state = State::Normal;
                    i += 1;
                }
                b'\n' => {
                    line_no += 1;
                    i += 1;
                }
                _ => i += 1,
            },
            State::MultilineBasic => match bytes[i] {
                b'\\' => {
                    if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                        line_no += 1;
                    }
                    i += 2.min(bytes.len() - i);
                }
                b'"' if bytes[i..].starts_with(b"\"\"\"") => {
                    while i < bytes.len() && bytes[i] == b'"' {
                        i += 1;
                    }
                    state = State::Normal;
                }
                b'\n' => {
                    line_no += 1;
                    i += 1;
                }
                _ => i += 1,
            },
            State::Literal => {
                if bytes[i] == b'\'' {
                    state = State::Normal;
                } else if bytes[i] == b'\n' {
                    line_no += 1;
                }
                i += 1;
            }
            State::MultilineLiteral => {
                if bytes[i..].starts_with(b"'''") {
                    while i < bytes.len() && bytes[i] == b'\'' {
                        i += 1;
                    }
                    state = State::Normal;
                } else {
                    if bytes[i] == b'\n' {
                        line_no += 1;
                    }
                    i += 1;
                }
            }
        }
    }

    comments
}
