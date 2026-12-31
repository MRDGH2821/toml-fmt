use std::collections::HashMap;
use std::io::Write;

use toml_edit::{DocumentMut, Item, Table, Value};

use crate::config::{
    Config, KeyQuote, QuoteStyle, SortMethod, SortOrder, TableKeysOrder, merge_opt, parse_key_path,
    validate_depth_pair,
};
use crate::format::{FileContext, advance_repeated_delim, step_literal_byte};

/// A path segment uniquely addressing a table, entry, or array-of-tables group.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum ScopeStep {
    Key(String),
    Index(usize),
}

/// One formatter behavior that a **Disabled Scope** can turn off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum FormatterOption {
    IndentStyle,
    IndentSize,
    TabWidth,
    MaxLineLength,
    EndOfLine,
    InsertFinalNewline,
    ArrayTrailingComma,
    TableBlankLines,
    AllowedBlankLines,
    AlignEntries,
    AlignComments,
    ExpandTableDepth,
    CollapseTableDepth,
    ExpandTables,
    CollapseTables,
    CollapseArraysOfTables,
    CollapseEmptyTables,
    SkipCollapseOnMaxLineLength,
    CollapseCommentedOnlyTables,
    ExpandInlineTables,
    ExpandEmptyInlineTables,
    ExpandNestedInlineTables,
    ExpandExplicitInlineTables,
    SortKeys,
    SortTables,
    SortArrays,
    SortInlineTables,
    QuoteKeys,
    QuoteStyle,
    ArrayTablesOrder,
    TableKeysOrder,
    SortMethod,
    TrimTrailingWhitespace,
}

impl FormatterOption {
    const COUNT: u32 = 33;

    const ALL: [FormatterOption; Self::COUNT as usize] = [
        Self::IndentStyle,
        Self::IndentSize,
        Self::TabWidth,
        Self::MaxLineLength,
        Self::EndOfLine,
        Self::InsertFinalNewline,
        Self::ArrayTrailingComma,
        Self::TableBlankLines,
        Self::AllowedBlankLines,
        Self::AlignEntries,
        Self::AlignComments,
        Self::ExpandTableDepth,
        Self::CollapseTableDepth,
        Self::ExpandTables,
        Self::CollapseTables,
        Self::CollapseArraysOfTables,
        Self::CollapseEmptyTables,
        Self::SkipCollapseOnMaxLineLength,
        Self::CollapseCommentedOnlyTables,
        Self::ExpandInlineTables,
        Self::ExpandEmptyInlineTables,
        Self::ExpandNestedInlineTables,
        Self::ExpandExplicitInlineTables,
        Self::SortKeys,
        Self::SortTables,
        Self::SortArrays,
        Self::SortInlineTables,
        Self::QuoteKeys,
        Self::QuoteStyle,
        Self::ArrayTablesOrder,
        Self::TableKeysOrder,
        Self::SortMethod,
        Self::TrimTrailingWhitespace,
    ];

    fn bit(self) -> u64 {
        1u64 << (self as u32)
    }

    pub(crate) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "indent_style" => Self::IndentStyle,
            "indent_size" => Self::IndentSize,
            "tab_width" => Self::TabWidth,
            "max_line_length" => Self::MaxLineLength,
            "end_of_line" => Self::EndOfLine,
            "insert_final_newline" => Self::InsertFinalNewline,
            "array_trailing_comma" => Self::ArrayTrailingComma,
            "table_blank_lines" => Self::TableBlankLines,
            "allowed_blank_lines" => Self::AllowedBlankLines,
            "align_entries" => Self::AlignEntries,
            "align_comments" => Self::AlignComments,
            "expand.table_depth" => Self::ExpandTableDepth,
            "collapse.table_depth" => Self::CollapseTableDepth,
            "expand.tables" => Self::ExpandTables,
            "collapse.tables" => Self::CollapseTables,
            "collapse.arrays_of_tables" => Self::CollapseArraysOfTables,
            "collapse.empty_tables" => Self::CollapseEmptyTables,
            "collapse.skip_on_max_line_length" => Self::SkipCollapseOnMaxLineLength,
            "collapse.commented_only_tables" => Self::CollapseCommentedOnlyTables,
            "expand.inline_tables" => Self::ExpandInlineTables,
            "expand.empty_inline_tables" => Self::ExpandEmptyInlineTables,
            "expand.nested_inline_tables" => Self::ExpandNestedInlineTables,
            "expand.explicit_inline_tables" => Self::ExpandExplicitInlineTables,
            "sort.keys" | "sort_keys" => Self::SortKeys,
            "sort.tables" | "sort_tables" => Self::SortTables,
            "sort.arrays" | "sort_arrays" => Self::SortArrays,
            "sort.inline_tables" | "sort_inline_tables" => Self::SortInlineTables,
            "sort.method" | "sort_method" => Self::SortMethod,
            "quote.keys" => Self::QuoteKeys,
            "quote.style" => Self::QuoteStyle,
            "array_tables_order" | "sort.array_tables_order" => Self::ArrayTablesOrder,
            "table_keys_order" | "sort.table_keys_order" => Self::TableKeysOrder,
            "trim_trailing_whitespace" => Self::TrimTrailingWhitespace,
            _ => return None,
        })
    }

    fn is_document_only(self) -> bool {
        matches!(
            self,
            Self::EndOfLine | Self::InsertFinalNewline | Self::TrimTrailingWhitespace
        )
    }
}

/// Set of formatter options disabled for one scope.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct DisableMask(u64);

const _: () = assert!(FormatterOption::COUNT <= u64::BITS);

impl DisableMask {
    pub(crate) fn all() -> Self {
        let mut mask = Self::default();
        for opt in FormatterOption::ALL {
            mask = mask.union(Self::from_option(opt));
        }
        mask
    }

    fn from_option(opt: FormatterOption) -> Self {
        Self(opt.bit())
    }

    pub(crate) fn contains(self, opt: FormatterOption) -> bool {
        self.0 & opt.bit() != 0
    }

    pub(crate) fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub(crate) fn is_all(self) -> bool {
        let mut all_bits = 0u64;
        for opt in FormatterOption::ALL {
            all_bits |= opt.bit();
        }
        self.0 == all_bits
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ParseContext {
    before_any_content: bool,
    attaches_to_next_node: bool,
}

impl ParseContext {
    // Validated in pass 1; pass 2 only extracts node-scoped fields from attached lines.
    const AST_ATTACHED: Self = Self {
        before_any_content: true,
        attaches_to_next_node: true,
    };
}

#[derive(Debug, Clone, Default)]
struct ParsedLine {
    file_disabled: Option<DisableMask>,
    directive: Directive,
}

/// Parsed settings from one or more `# toml-fmt:` **Comment Directives**.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Directive {
    pub array_tables_order: Option<SortOrder>,
    pub table_keys_order: Option<TableKeysOrder>,
    pub sort_method: Option<SortMethod>,
    pub expand_table_depth: Option<usize>,
    pub collapse_table_depth: Option<usize>,
    pub expand_tables: Option<Vec<String>>,
    pub expand_inline_tables: Option<bool>,
    pub collapse_tables: Option<Vec<String>>,
    pub collapse_arrays_of_tables: Option<bool>,
    pub collapse_empty_tables: Option<bool>,
    pub collapse_skip_on_max_line_length: Option<bool>,
    pub collapse_commented_only_tables: Option<bool>,
    pub quote_keys: Option<KeyQuote>,
    pub quote_style: Option<QuoteStyle>,
    pub disabled: Option<DisableMask>,
}

impl Directive {
    pub(crate) fn merge_from(&mut self, other: &Directive) {
        merge_opt(&mut self.array_tables_order, &other.array_tables_order);
        merge_opt(&mut self.table_keys_order, &other.table_keys_order);
        merge_opt(&mut self.sort_method, &other.sort_method);
        merge_opt(&mut self.quote_keys, &other.quote_keys);
        merge_opt(&mut self.quote_style, &other.quote_style);
        merge_opt(&mut self.expand_table_depth, &other.expand_table_depth);
        merge_opt(&mut self.expand_inline_tables, &other.expand_inline_tables);
        merge_opt(&mut self.collapse_table_depth, &other.collapse_table_depth);
        for (dst, src) in [
            (&mut self.expand_tables, &other.expand_tables),
            (&mut self.collapse_tables, &other.collapse_tables),
        ] {
            merge_opt(dst, src);
        }
        crate::config::merge_collapse_bools!(self, other);
        if let Some(src) = other.disabled {
            self.disabled = Some(self.disabled.map_or(src, |dst| dst.union(src)));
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
    pub(crate) fn document_disabled_mask(&self) -> DisableMask {
        self.doc.disabled.unwrap_or_default()
    }

    /// True when every formatter option is disabled at document level.
    pub(crate) fn is_document_disabled(&self) -> bool {
        self.document_disabled_mask().is_all()
    }

    /// Union of the disabled option masks for `path` and its ancestors.
    pub(crate) fn disabled_options(&self, path: &[ScopeStep]) -> DisableMask {
        let mut mask = self.document_disabled_mask();
        for len in 1..=path.len() {
            let prefix = &path[..len];
            if matches!(prefix.last(), Some(ScopeStep::Key(_)))
                && let Some(mask_here) = self.aot_groups.get(prefix).and_then(|d| d.disabled)
            {
                mask = mask.union(mask_here);
            }
            if let Some(mask_here) = self.tables.get(prefix).and_then(|d| d.disabled) {
                mask = mask.union(mask_here);
            }
        }
        if let Some(mask_here) = self.entries.get(path).and_then(|d| d.disabled) {
            mask = mask.union(mask_here);
        }
        mask
    }

    pub(crate) fn option_disabled(&self, path: &[ScopeStep], opt: FormatterOption) -> bool {
        self.disabled_options(path).contains(opt)
    }

    pub(crate) fn is_all_disabled(&self, path: &[ScopeStep]) -> bool {
        self.disabled_options(path).is_all()
    }

    /// True when `path` or any descendant disables `opt`.
    pub(crate) fn subtree_disables_option(&self, path: &[ScopeStep], opt: FormatterOption) -> bool {
        if self.disabled_options(path).contains(opt) {
            return true;
        }
        let has_option = |d: &Directive| d.disabled.is_some_and(|m| m.contains(opt));
        self.tables
            .iter()
            .any(|(k, d)| k.starts_with(path) && has_option(d))
            || self
                .entries
                .iter()
                .any(|(k, d)| k.starts_with(path) && has_option(d))
            || self
                .aot_groups
                .iter()
                .any(|(k, d)| k.starts_with(path) && has_option(d))
    }

    pub(crate) fn effective_doc_config(&self, config: &Config) -> Config {
        let mut effective = config.clone();
        let cli = &config.cli_overrides;

        if let Some(depth) = self.doc.expand_table_depth
            && cli.expand_table_depth.is_none()
        {
            effective.expand.table_depth = Some(depth);
        }
        if let Some(v) = self.doc.expand_inline_tables
            && cli.expand_inline_tables.is_none()
        {
            effective.expand.inline_tables = v;
        }
        if let Some(depth) = self.doc.collapse_table_depth
            && cli.collapse_table_depth.is_none()
        {
            effective.collapse.table_depth = Some(depth);
        }
        if let Some(v) = self.doc.collapse_arrays_of_tables
            && cli.collapse_arrays_of_tables.is_none()
        {
            effective.collapse.arrays_of_tables = v;
        }
        if let Some(v) = self.doc.collapse_empty_tables
            && cli.collapse_empty_tables.is_none()
        {
            effective.collapse.empty_tables = v;
        }
        if let Some(v) = self.doc.collapse_skip_on_max_line_length
            && cli.collapse_skip_on_max_line_length.is_none()
        {
            effective.collapse.skip_on_max_line_length = v;
        }
        if let Some(v) = self.doc.collapse_commented_only_tables
            && cli.collapse_commented_only_tables.is_none()
        {
            effective.collapse.commented_only_tables = v;
        }
        if let Some(method) = self.doc.sort_method
            && cli.sort_method.is_none()
        {
            effective.sort_method = method;
        }
        if let Some(order) = self.doc.table_keys_order
            && cli.table_keys_order.is_none()
        {
            effective.table_keys_order = order;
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
        if self.doc.table_keys_order.is_some()
            && cli.sort_keys.is_none()
            && !self
                .document_disabled_mask()
                .contains(FormatterOption::SortKeys)
        {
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

    fn effective_scoped_directive(
        &self,
        path: &[ScopeStep],
        scoped: &HashMap<Vec<ScopeStep>, Directive>,
    ) -> Directive {
        let mut out = if path.len() > 1 {
            self.effective_table_directive(&path[..path.len() - 1])
        } else {
            self.doc.clone()
        };
        if let Some(d) = scoped.get(path) {
            out.merge_from(d);
        }
        out
    }

    /// Merge document, ancestor/self table, and direct entry directives along `path`.
    pub(crate) fn effective_entry_directive(&self, path: &[ScopeStep]) -> Directive {
        self.effective_scoped_directive(path, &self.entries)
    }

    /// Return the directive scoped to an array-of-tables group at `path` (merging
    /// doc directive, ancestor table directives, and the group's own directive).
    pub(crate) fn effective_aot_directive(&self, path: &[ScopeStep]) -> Directive {
        self.effective_scoped_directive(path, &self.aot_groups)
    }
}

/// Return true if a trimmed comment line is a `#:` document header line
/// (such as `#:schema`, `#:tombi`, or `#:taplo`).
pub(crate) fn is_foreign_header_line(trimmed: &str) -> bool {
    trimmed.starts_with("#:")
}

/// Return true if a trimmed comment line is a `# toml-fmt:` directive.
pub(crate) fn is_value_directive_line(trimmed: &str) -> bool {
    let Some(after_hash) = trimmed.strip_prefix('#') else {
        return false;
    };
    let rest = after_hash.trim_start_matches([' ', '\t']);
    rest.starts_with("toml-fmt:")
}

/// Return true if a `# toml-fmt:` directive line includes `disable-file`.
fn is_disable_file_directive_line(trimmed: &str) -> bool {
    let Some(body) = value_directive_body(trimmed) else {
        return false;
    };
    if body.is_empty() {
        return false;
    }
    let ctx = ParseContext {
        before_any_content: true,
        attaches_to_next_node: true,
    };
    parse_directive_body(body, ctx).is_ok_and(|parsed| parsed.file_disabled.is_some())
}

/// Split a leading node prefix into `(stationary, attached)`.
///
/// Stationary lines stay anchored at the top of the document across sorting and
/// reshaping:
/// - Any `#:` header line (e.g. `#:schema`, `#:tombi`, `#:taplo`), regardless of
///   whether a blank line follows it.
/// - Any `# toml-fmt:` line containing `disable-file` in the leading comment block,
///   regardless of whether a blank line follows it.
/// - Any `# toml-fmt:` line separated by at least one blank line from the node.
pub(crate) fn split_stationary_header_prefix(raw: &str) -> Option<(String, String)> {
    let lines: Vec<&str> = raw.split_inclusive('\n').collect();
    let last_stationary = lines.iter().enumerate().rev().find_map(|(idx, line)| {
        let trimmed = line.trim_start();
        if is_foreign_header_line(trimmed) || is_disable_file_directive_line(trimmed) {
            return Some(idx);
        }
        if is_value_directive_line(trimmed) && lines[idx + 1..].iter().any(|l| l.trim().is_empty())
        {
            return Some(idx);
        }
        None
    })?;
    let mut split_at = last_stationary + 1;
    while split_at < lines.len() && lines[split_at].trim().is_empty() {
        split_at += 1;
    }
    Some((lines[..split_at].concat(), lines[split_at..].concat()))
}

/// Parse and validate all `# toml-fmt:` directives from `normalized` and `doc`.
///
/// `disable-file` applies to the whole document anywhere in the leading comment block
/// before the first TOML content token; `disable` attaches to the immediately following
/// node. Other `# toml-fmt:` settings apply to the whole document when separated from the
/// first TOML content token by at least one blank line, and otherwise attach to the next node.
pub(crate) fn parse_directives(
    normalized: &str,
    doc: &DocumentMut,
    file_context: &FileContext,
) -> Result<DocumentDirectives, String> {
    let mut out = DocumentDirectives::default();
    DEPRECATED_SORT_NAMES.with(|names| names.borrow_mut().clear());
    NESTED_SORT_NAMES.with(|names| names.borrow_mut().clear());
    let raw_lines: Vec<&str> = normalized.lines().collect();
    let first_content_line = scan_first_content_line(normalized);

    // 1. Scan raw source outside strings to validate every `# toml-fmt:` line and
    // collect document-level directives.
    for comment in scan_comments(normalized) {
        if !is_value_directive_line(comment.text) {
            continue;
        }
        let body = value_directive_body(comment.text).unwrap_or("");
        if body.is_empty() {
            return Err(directive_error(
                file_context,
                comment.line_no,
                "empty comment directive '# toml-fmt:'",
            ));
        }
        let is_doc_scope = comment.before_any_content
            && match first_content_line {
                Some(content_line) => raw_lines
                    .get(comment.line_no..content_line.saturating_sub(1))
                    .is_some_and(|between| between.iter().any(|l| l.trim().is_empty())),
                None => true,
            };
        let ctx = ParseContext {
            before_any_content: comment.before_any_content,
            attaches_to_next_node: !is_doc_scope
                && comment_attaches_to_next_node(&raw_lines, comment.line_no),
        };
        let parsed = parse_directive_body(body, ctx)
            .map_err(|msg| directive_error(file_context, comment.line_no, &msg))?;

        if let Some(file_mask) = parsed.file_disabled {
            out.doc.disabled = Some(
                out.doc
                    .disabled
                    .map_or(file_mask, |dst| dst.union(file_mask)),
            );
        }
        if is_doc_scope {
            out.doc.merge_from(&parsed.directive);
        }
    }

    // 2. Validate merged document-level depth pair, then collect attached directives.
    validate_depth_pair(out.doc.expand_table_depth, out.doc.collapse_table_depth, "")
        .map_err(|msg| format_ctx_error(file_context, &msg))?;

    let mut path = Vec::new();
    collect_ast_directives(doc.as_table(), &mut path, &mut out);

    let old_names = DEPRECATED_SORT_NAMES.with(|names| names.borrow().clone());
    let new_names = NESTED_SORT_NAMES.with(|names| names.borrow().clone());
    for old in &old_names {
        if new_names.iter().any(|name| name == old) {
            return Err(format_ctx_error(
                file_context,
                &format!("cannot mix deprecated sort name with '{old}' in the same file"),
            ));
        }
    }
    if !old_names.is_empty() {
        let mut seen = Vec::new();
        for canonical in old_names {
            if seen.contains(&canonical) {
                continue;
            }
            seen.push(canonical);
            let old = match canonical {
                "sort.keys" => "sort_keys",
                "sort.tables" => "sort_tables",
                "sort.arrays" => "sort_arrays",
                "sort.inline_tables" => "sort_inline_tables",
                "sort.table_keys_order" => "table_keys_order",
                "sort.array_tables_order" => "array_tables_order",
                _ => "sort_method",
            };
            let _ = writeln!(
                std::io::stderr(),
                "toml-fmt: deprecated directive or mask name '{old}'; use '{canonical}' (accepted with a warning in 0.3.0, rejected in 0.4.0)"
            );
        }
    }

    Ok(out)
}

fn format_ctx_error(file_context: &FileContext, msg: &str) -> String {
    match &file_context.path {
        Some(path) => format!("{}: {msg}", path.display()),
        None => msg.to_owned(),
    }
}

impl DocumentDirectives {
    /// Validate that `expand.table_depth <= collapse.table_depth` after applying
    /// document and scoped directives onto `effective_config`.
    pub(crate) fn validate_effective_depths(
        &self,
        effective_config: &Config,
        file_context: &FileContext,
    ) -> Result<(), String> {
        validate_depth_pair(
            effective_config.expand.table_depth,
            effective_config.collapse.table_depth,
            "",
        )
        .map_err(|msg| format_ctx_error(file_context, &msg))?;

        let cli = &effective_config.cli_overrides;
        for path in self.tables.keys().chain(self.aot_groups.keys()) {
            let dir = self.effective_table_directive(path);
            let expand = cli
                .expand_table_depth
                .or(dir.expand_table_depth)
                .or(effective_config.expand.table_depth);
            let collapse = cli
                .collapse_table_depth
                .or(dir.collapse_table_depth)
                .or(effective_config.collapse.table_depth);
            validate_depth_pair(expand, collapse, "")
                .map_err(|msg| format_ctx_error(file_context, &msg))?;
        }
        Ok(())
    }
}

fn scan_first_content_line(input: &str) -> Option<usize> {
    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        return Some(idx + 1);
    }
    None
}

fn comment_attaches_to_next_node(raw_lines: &[&str], line_no: usize) -> bool {
    let mut idx = line_no;
    while idx < raw_lines.len() {
        let trimmed = raw_lines[idx].trim();
        if trimmed.is_empty() {
            return false;
        }
        if trimmed.starts_with('#') {
            idx += 1;
            continue;
        }
        return true;
    }
    false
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
                if sub.is_dotted() {
                    record_key_directives(table, key_str, path, out, false);
                }
                collect_ast_directives(sub, path, out);
            }
            Item::ArrayOfTables(aot) => {
                for (idx, sub) in aot.iter().enumerate() {
                    if let Some(raw) = sub.decor().prefix().and_then(|r| r.as_str()) {
                        let mut dir = parse_attached_directives(raw);
                        if !dir.is_empty() {
                            if idx == 0 {
                                if let Some(mask) = dir.disabled.take() {
                                    let mut elem_path = path.clone();
                                    elem_path.push(ScopeStep::Index(0));
                                    out.tables.entry(elem_path).or_default().disabled = Some(mask);
                                }
                                if !dir.is_empty() {
                                    register_reshape_path_hints(&dir, out);
                                    out.aot_groups
                                        .entry(path.clone())
                                        .or_default()
                                        .merge_from(&dir);
                                }
                            } else {
                                let mut elem_path = path.clone();
                                elem_path.push(ScopeStep::Index(idx));
                                register_reshape_path_hints(&dir, out);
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
                record_key_directives(table, key_str, path, out, true);
            }
            Item::None => {}
        }
        path.pop();
    }
}

fn record_key_directives(
    table: &Table,
    key_str: &str,
    path: &[ScopeStep],
    out: &mut DocumentDirectives,
    is_entry: bool,
) {
    let Some(k) = table.key(key_str) else {
        return;
    };
    let mut dir = Directive::default();
    if let Some(raw) = k.leaf_decor().prefix().and_then(|r| r.as_str()) {
        dir.merge_from(&parse_attached_directives(raw));
    }
    if let Some(raw) = k.dotted_decor().prefix().and_then(|r| r.as_str()) {
        dir.merge_from(&parse_attached_directives(raw));
    }
    if !dir.is_empty() {
        register_reshape_path_hints(&dir, out);
        let map = if is_entry {
            &mut out.entries
        } else {
            &mut out.tables
        };
        map.entry(path.to_vec()).or_default().merge_from(&dir);
    }
}

/// Register explicit `expand_tables` / `collapse_tables` paths from an inline directive
/// onto the named target table paths so directives attached to a dotted entry or parent
/// table reliably reach `reshape_document`.
fn register_reshape_path_hints(dir: &Directive, out: &mut DocumentDirectives) {
    fn register_list(
        list: Option<&Vec<String>>,
        out: &mut DocumentDirectives,
        pick: fn(&mut Directive) -> &mut Option<Vec<String>>,
    ) {
        if let Some(paths) = list {
            for raw in paths {
                if let Ok(segments) = parse_key_path(raw) {
                    let target: Vec<ScopeStep> = segments.into_iter().map(ScopeStep::Key).collect();
                    let entry = out.tables.entry(target).or_default();
                    pick(entry).get_or_insert_with(Vec::new).push(raw.clone());
                }
            }
        }
    }

    register_list(dir.expand_tables.as_ref(), out, |d| &mut d.expand_tables);
    register_list(dir.collapse_tables.as_ref(), out, |d| {
        &mut d.collapse_tables
    });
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
            && let Ok(parsed) = parse_directive_body(body, ParseContext::AST_ATTACHED)
        {
            combined.merge_from(&parsed.directive);
        }
    }
    combined
}

/// Parse the key-value payload of a single directive line as a TOML inline table body.
fn parse_directive_body(body: &str, ctx: ParseContext) -> Result<ParsedLine, String> {
    let wrapped = format!("__d = {{ {body} }}");
    let doc: DocumentMut = wrapped
        .parse()
        .map_err(|err| format!("invalid directive syntax '{body}': {err}"))?;

    let table = doc
        .get("__d")
        .and_then(Item::as_value)
        .and_then(Value::as_inline_table)
        .ok_or_else(|| format!("invalid directive syntax '{body}'"))?;

    let mut out = ParsedLine::default();
    let dir = &mut out.directive;

    for (key, value) in table.iter() {
        match key {
            "array_tables_order" | "sort.array_tables_order" => {
                if key == "array_tables_order" {
                    DEPRECATED_SORT_NAMES
                        .with(|names| names.borrow_mut().push("sort.array_tables_order"));
                } else {
                    NESTED_SORT_NAMES
                        .with(|names| names.borrow_mut().push("sort.array_tables_order"));
                }
                dir.array_tables_order = Some(parse_sort_order(key, value)?);
            }
            "table_keys_order" | "sort.table_keys_order" => {
                if key == "table_keys_order" {
                    DEPRECATED_SORT_NAMES
                        .with(|names| names.borrow_mut().push("sort.table_keys_order"));
                } else {
                    NESTED_SORT_NAMES
                        .with(|names| names.borrow_mut().push("sort.table_keys_order"));
                }
                dir.table_keys_order = Some(parse_table_keys_order(key, value)?);
            }
            "sort_method" | "sort.method" | "method" => {
                if key == "sort_method" {
                    DEPRECATED_SORT_NAMES.with(|names| names.borrow_mut().push("sort.method"));
                } else if key == "sort.method" {
                    NESTED_SORT_NAMES.with(|names| names.borrow_mut().push("sort.method"));
                }
                dir.sort_method = Some(parse_sort_method(key, value)?);
            }
            "sort" => {
                let sort_tbl = value.as_inline_table().ok_or_else(|| {
                    "invalid value for directive 'sort': expected a table".to_owned()
                })?;
                for (sub_key, sub_val) in sort_tbl.iter() {
                    let full_key = format!("sort.{sub_key}");
                    match sub_key {
                        "method" => {
                            NESTED_SORT_NAMES.with(|names| names.borrow_mut().push("sort.method"));
                            dir.sort_method = Some(parse_sort_method(&full_key, sub_val)?);
                        }
                        "table_keys_order" => {
                            NESTED_SORT_NAMES
                                .with(|names| names.borrow_mut().push("sort.table_keys_order"));
                            dir.table_keys_order =
                                Some(parse_table_keys_order(&full_key, sub_val)?);
                        }
                        "array_tables_order" => {
                            NESTED_SORT_NAMES
                                .with(|names| names.borrow_mut().push("sort.array_tables_order"));
                            dir.array_tables_order = Some(parse_sort_order(&full_key, sub_val)?);
                        }
                        _ => {
                            return Err(format!("unknown directive key '{full_key}'"));
                        }
                    }
                }
            }
            "expand" => {
                let expand_tbl = value.as_inline_table().ok_or_else(|| {
                    "invalid value for directive 'expand': expected a table".to_owned()
                })?;
                for (sub_key, sub_val) in expand_tbl.iter() {
                    let full_key = format!("expand.{sub_key}");
                    match sub_key {
                        "table_depth" => {
                            dir.expand_table_depth =
                                Some(parse_non_negative_usize(&full_key, sub_val)?);
                        }
                        "tables" => {
                            dir.expand_tables = Some(parse_key_path_list(&full_key, sub_val)?);
                        }
                        "inline_tables" => {
                            dir.expand_inline_tables = Some(expect_bool(&full_key, sub_val)?);
                        }
                        _ => {
                            return Err(format!("unknown directive key '{full_key}'"));
                        }
                    }
                }
            }
            "collapse" => {
                let collapse_tbl = value.as_inline_table().ok_or_else(|| {
                    "invalid value for directive 'collapse': expected a table".to_owned()
                })?;
                for (sub_key, sub_val) in collapse_tbl.iter() {
                    let full_key = format!("collapse.{sub_key}");
                    match sub_key {
                        "table_depth" => {
                            dir.collapse_table_depth =
                                Some(parse_non_negative_usize(&full_key, sub_val)?);
                        }
                        "tables" => {
                            dir.collapse_tables = Some(parse_key_path_list(&full_key, sub_val)?);
                        }
                        "arrays_of_tables" => {
                            dir.collapse_arrays_of_tables = Some(expect_bool(&full_key, sub_val)?);
                        }
                        "empty_tables" => {
                            dir.collapse_empty_tables = Some(expect_bool(&full_key, sub_val)?);
                        }
                        "skip_on_max_line_length" => {
                            dir.collapse_skip_on_max_line_length =
                                Some(expect_bool(&full_key, sub_val)?);
                        }
                        "commented_only_tables" => {
                            dir.collapse_commented_only_tables =
                                Some(expect_bool(&full_key, sub_val)?);
                        }
                        _ => {
                            return Err(format!("unknown directive key '{full_key}'"));
                        }
                    }
                }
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
            "disable-file" => {
                if !ctx.before_any_content {
                    return Err(
                        "invalid directive 'disable-file': must appear in the leading comment block before any TOML content"
                            .to_owned(),
                    );
                }
                let mask = parse_disable_mask(key, value, false)?;
                out.file_disabled = Some(out.file_disabled.map_or(mask, |dst| dst.union(mask)));
            }
            "disable" => {
                if !ctx.attaches_to_next_node {
                    return Err(
                        "invalid directive 'disable': must be directly above a TOML node; use 'disable-file' to disable options for the whole file"
                            .to_owned(),
                    );
                }
                let mask = parse_disable_mask(key, value, true)?;
                dir.disabled = Some(dir.disabled.map_or(mask, |dst| dst.union(mask)));
            }
            other => {
                return Err(format!("unknown directive key '{other}'"));
            }
        }
    }

    validate_depth_pair(dir.expand_table_depth, dir.collapse_table_depth, "")?;
    Ok(out)
}

fn deprecated_sort_mask_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "sort_keys" => "sort.keys",
        "sort_tables" => "sort.tables",
        "sort_arrays" => "sort.arrays",
        "sort_inline_tables" => "sort.inline_tables",
        "sort_method" => "sort.method",
        "table_keys_order" => "sort.table_keys_order",
        "array_tables_order" => "sort.array_tables_order",
        _ => return None,
    })
}

fn nested_sort_mask_name(name: &str) -> Option<&'static str> {
    Some(match name {
        "sort.keys" => "sort.keys",
        "sort.tables" => "sort.tables",
        "sort.arrays" => "sort.arrays",
        "sort.inline_tables" => "sort.inline_tables",
        "sort.method" => "sort.method",
        "sort.table_keys_order" => "sort.table_keys_order",
        "sort.array_tables_order" => "sort.array_tables_order",
        _ => return None,
    })
}

thread_local! {
    static DEPRECATED_SORT_NAMES: std::cell::RefCell<Vec<&'static str>> =
        const { std::cell::RefCell::new(Vec::new()) };
    static NESTED_SORT_NAMES: std::cell::RefCell<Vec<&'static str>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

fn parse_disable_mask(key: &str, value: &Value, node_scoped: bool) -> Result<DisableMask, String> {
    let Some(arr) = value.as_array() else {
        return Err(format!(
            "invalid value for directive '{key}': expected an array of formatter option names"
        ));
    };
    let mut mask = DisableMask::default();
    for elem in arr.iter() {
        let Some(name) = elem.as_str() else {
            return Err(format!(
                "invalid value for directive '{key}': expected an array of formatter option names"
            ));
        };
        if name == "all" {
            mask = DisableMask::all();
            continue;
        }
        let Some(opt) = FormatterOption::parse(name) else {
            return Err(format!(
                "invalid value for directive '{key}': unknown formatter option '{name}'"
            ));
        };
        if let Some(canonical) = deprecated_sort_mask_name(name) {
            DEPRECATED_SORT_NAMES.with(|names| names.borrow_mut().push(canonical));
        }
        if let Some(canonical) = nested_sort_mask_name(name) {
            NESTED_SORT_NAMES.with(|names| names.borrow_mut().push(canonical));
        }
        if node_scoped && opt.is_document_only() {
            return Err(format!(
                "invalid value for directive '{key}': formatter option '{name}' applies to the whole file and can only be used with 'disable-file'"
            ));
        }
        mask = mask.union(DisableMask::from_option(opt));
    }
    Ok(mask)
}

fn expect_bool(key: &str, value: &Value) -> Result<bool, String> {
    match value {
        Value::Boolean(b) => Ok(*b.value()),
        _ => Err(format!(
            "invalid value for directive '{key}': expected a boolean"
        )),
    }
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

fn parse_table_keys_order(key: &str, value: &Value) -> Result<TableKeysOrder, String> {
    match expect_str(key, value)? {
        "ascending" => Ok(TableKeysOrder::Ascending),
        "descending" => Ok(TableKeysOrder::Descending),
        "schema" => Ok(TableKeysOrder::Schema),
        other => Err(format!(
            "invalid value for directive '{key}': expected \"ascending\", \"descending\", or \"schema\", got \"{other}\""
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
fn step_escaped_byte(bytes: &[u8], i: usize, line_no: &mut usize) -> usize {
    if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
        *line_no += 1;
    }
    i + 2.min(bytes.len() - i)
}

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
                b'\\' => i = step_escaped_byte(bytes, i, &mut line_no),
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
                b'\\' => i = step_escaped_byte(bytes, i, &mut line_no),
                b'"' if bytes[i..].starts_with(b"\"\"\"") => {
                    i = advance_repeated_delim(bytes, i, b'"');
                    state = State::Normal;
                }
                b'\n' => {
                    line_no += 1;
                    i += 1;
                }
                _ => i += 1,
            },
            State::Literal | State::MultilineLiteral => {
                let multiline = state == State::MultilineLiteral;
                let (next_i, closed) = step_literal_byte(bytes, i, multiline);
                if !closed && bytes[i] == b'\n' {
                    line_no += 1;
                }
                i = next_i;
                if closed {
                    state = State::Normal;
                }
            }
        }
    }

    comments
}
