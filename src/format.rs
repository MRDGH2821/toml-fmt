use std::fmt;
use std::path::PathBuf;

use toml_edit::{Array, Decor, DocumentMut, InlineTable, Item, Key, KeyMut, Table, Value};

use crate::config::{Config, EndOfLine, IndentStyle, TomlVersion};
use crate::directives::{DisableMask, FormatterOption};

/// Metadata about the input being formatted.
#[derive(Debug, Clone, Default)]
pub struct FileContext {
    /// Source file path, when known (used in diagnostics).
    pub path: Option<PathBuf>,
}

/// Error returned when TOML input cannot be parsed or violates the target spec version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    pub message: String,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FormatError {}

/// Format TOML `input` according to `config` and `file_context`.
pub fn format(
    input: &str,
    config: &Config,
    file_context: &FileContext,
) -> Result<String, FormatError> {
    let normalized = if input.contains("\r\n") {
        input.replace("\r\n", "\n")
    } else {
        input.to_owned()
    };

    let mut doc: DocumentMut = normalized
        .parse()
        .map_err(|err: toml_edit::TomlError| format_error(file_context, &err.to_string()))?;

    if config.toml_version == TomlVersion::V1_0_0 {
        validate_v1_0(&normalized, &doc).map_err(|msg| format_error(file_context, msg))?;
    }

    let directives = crate::directives::parse_directives(&normalized, &doc, file_context)
        .map_err(|msg| FormatError { message: msg })?;
    if directives.is_document_disabled() {
        return Ok(input.to_owned());
    }
    let doc_mask = directives.document_disabled_mask();
    let eol = if doc_mask.contains(FormatterOption::EndOfLine) {
        resolve_line_ending(input, EndOfLine::Auto)
    } else {
        resolve_line_ending(input, config.end_of_line)
    };
    let effective_config = directives.effective_doc_config(config);
    directives
        .validate_effective_depths(&effective_config, file_context)
        .map_err(|msg| FormatError { message: msg })?;

    crate::quote::normalize_quotes(&mut doc, &effective_config, &directives);
    let aot_snapshots =
        crate::array_table_sort::capture_sort_keys(&doc, &effective_config, &directives);
    crate::array_table_sort::apply_sorted_arrays(&mut doc, aot_snapshots);
    crate::reshape::reshape_document(&mut doc, &effective_config, &directives);
    let manifest = file_context.path.as_ref().and_then(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .and_then(crate::schema_order::manifest_for_basename)
    });
    crate::sort::sort_document(&mut doc, &effective_config, &directives, manifest);

    format_document(&mut doc, &effective_config, &directives);

    let mut output = doc.to_string();
    if effective_config.trim_trailing_whitespace
        && !doc_mask.contains(FormatterOption::TrimTrailingWhitespace)
    {
        output = trim_trailing_ws_outside_multiline_strings(&output);
    }
    let insert_final_newline = if doc_mask.contains(FormatterOption::InsertFinalNewline) {
        input.ends_with('\n')
    } else {
        effective_config.insert_final_newline
    };
    output = apply_final_newline(output, insert_final_newline);
    if eol == "\r\n" {
        output = output.replace('\n', "\r\n");
    }

    Ok(output)
}

fn format_error(file_context: &FileContext, msg: &str) -> FormatError {
    let message = match &file_context.path {
        Some(path) => format!("{}: {msg}", path.display()),
        None => msg.to_owned(),
    };
    FormatError { message }
}

fn resolve_line_ending(input: &str, setting: EndOfLine) -> &'static str {
    match setting {
        EndOfLine::Lf => "\n",
        EndOfLine::Crlf => "\r\n",
        EndOfLine::Auto => {
            let bytes = input.as_bytes();
            let mut crlf = 0usize;
            let mut lf = 0usize;
            let mut i = 0usize;
            while i < bytes.len() {
                if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                    crlf += 1;
                    i += 2;
                } else if bytes[i] == b'\n' {
                    lf += 1;
                    i += 1;
                } else {
                    i += 1;
                }
            }
            if crlf > lf { "\r\n" } else { "\n" }
        }
    }
}

fn indent_unit(config: &Config) -> String {
    match config.indent_style {
        IndentStyle::Space => " ".repeat(config.effective_indent_width()),
        IndentStyle::Tab => "\t".to_owned(),
    }
}

pub(crate) fn visual_width(s: &str, tab_width: usize) -> usize {
    let mut width = 0usize;
    for ch in s.chars() {
        if ch == '\t' {
            width += tab_width;
        } else {
            width += 1;
        }
    }
    width
}

fn format_document(
    doc: &mut DocumentMut,
    config: &Config,
    directives: &crate::directives::DocumentDirectives,
) {
    let unit = indent_unit(config);
    let doc_mask = directives.document_disabled_mask();

    // Format root table entries.
    let root_has_entries = !doc.as_table().get_values().is_empty();
    let root_trailing = doc.trailing().as_str().unwrap_or("").to_owned();
    if !doc_mask.contains(FormatterOption::AllowedBlankLines) && root_trailing.contains('\n') {
        doc.set_trailing(cap_blank_lines_in_text(
            &root_trailing,
            config.allowed_blank_lines,
        ));
    }
    let mut scope_path = Vec::new();
    format_table_entries(doc.as_table_mut(), config, &unit, directives, &scope_path);

    // Collect nested tables in output order (matching `toml_edit`'s Display order)
    // to normalize `table_blank_lines` accurately.
    let mut saw_content = root_has_entries;
    normalize_nested_tables(
        doc.as_table_mut(),
        config,
        &unit,
        directives,
        &mut scope_path,
        &mut saw_content,
    );
}

pub(crate) fn effective_table_position(table: &Table) -> isize {
    if let Some(pos) = table.position() {
        return pos;
    }
    table
        .iter()
        .filter_map(|(_, item)| match item {
            Item::Table(sub) if !sub.is_dotted() => Some(effective_table_position(sub)),
            Item::ArrayOfTables(aot) => aot.iter().next().map(effective_table_position),
            _ => None,
        })
        .min()
        .unwrap_or(isize::MAX)
}

pub(crate) fn collect_child_table_order(
    table: &Table,
    min_aot_pos: bool,
) -> Vec<(isize, String, bool)> {
    let mut keys: Vec<(isize, String, bool)> = table
        .iter()
        .filter_map(|(k, item)| match item {
            Item::Table(sub) if !sub.is_dotted() => {
                Some((effective_table_position(sub), k.to_owned(), false))
            }
            Item::ArrayOfTables(aot) => {
                let first_pos = if min_aot_pos {
                    aot.iter().map(effective_table_position).min()
                } else {
                    aot.iter().next().map(effective_table_position)
                }
                .unwrap_or(isize::MAX);
                Some((first_pos, k.to_owned(), true))
            }
            _ => None,
        })
        .collect();
    keys.sort_by_key(|(pos, _, _)| *pos);
    keys
}

pub(crate) fn prepend_decor_prefix(decor: &mut Decor, prefix: &str) {
    let existing = decor
        .prefix()
        .and_then(|r| r.as_str())
        .unwrap_or("")
        .to_owned();
    let mut combined = prefix.to_owned();
    if !combined.ends_with('\n') {
        combined.push('\n');
    }
    combined.push_str(existing.trim_start_matches('\n'));
    decor.set_prefix(combined);
}

pub(crate) struct ItemComments {
    pub inline: Vec<Option<String>>,
    pub leading: Vec<Vec<String>>,
    pub footer: Vec<String>,
    pub has_any: bool,
}

pub(crate) fn extract_array_comments(arr: &Array, raw_trailing: &str) -> ItemComments {
    extract_item_comments(
        arr.iter().map(|elem| {
            (
                elem.decor()
                    .prefix()
                    .and_then(|r| r.as_str())
                    .unwrap_or("")
                    .to_owned(),
                elem.decor()
                    .suffix()
                    .and_then(|r| r.as_str())
                    .unwrap_or("")
                    .to_owned(),
            )
        }),
        raw_trailing,
    )
}

pub(crate) fn extract_item_comments(
    pairs: impl IntoIterator<Item = (String, String)>,
    raw_trailing: &str,
) -> ItemComments {
    let pairs: Vec<(String, String)> = pairs.into_iter().collect();
    let len = pairs.len();
    let mut inline: Vec<Option<String>> = vec![None; len];
    let mut leading: Vec<Vec<String>> = vec![Vec::new(); len];

    for (i, (prefix, suffix)) in pairs.iter().enumerate() {
        let (inl, lead) = split_decor_comments(prefix);
        if i > 0 && inl.is_some() {
            inline[i - 1] = inl;
        } else if let Some(c) = inl {
            leading[i].push(c);
        }
        leading[i].extend(lead);

        if let Some(idx) = suffix.find('#') {
            inline[i] = Some(suffix[idx..].trim_end_matches([' ', '\t']).to_owned());
        }
    }

    let (last_inline, footer) = split_decor_comments(raw_trailing);
    if len > 0 && inline[len - 1].is_none() {
        inline[len - 1] = last_inline;
    }

    let has_any = inline.iter().any(Option::is_some)
        || leading.iter().any(|v| !v.is_empty())
        || !footer.is_empty();

    ItemComments {
        inline,
        leading,
        footer,
        has_any,
    }
}

pub(crate) fn build_container_trailing(
    last_inline: Option<&str>,
    footer: &[String],
    child_indent: &str,
    parent_indent: &str,
) -> String {
    let mut trailing = String::new();
    if let Some(last_c) = last_inline {
        trailing.push(' ');
        trailing.push_str(last_c);
    }
    for comment_line in footer {
        trailing.push('\n');
        trailing.push_str(child_indent);
        trailing.push_str(comment_line);
    }
    trailing.push('\n');
    trailing.push_str(parent_indent);
    trailing
}

pub(crate) fn step_literal_byte(bytes: &[u8], i: usize, multiline: bool) -> (usize, bool) {
    if multiline {
        if bytes[i..].starts_with(b"'''") {
            (advance_repeated_delim(bytes, i, b'\''), true)
        } else {
            (i + 1, false)
        }
    } else {
        (i + 1, bytes[i] == b'\'')
    }
}

pub(crate) fn advance_repeated_delim(bytes: &[u8], start: usize, delim: u8) -> usize {
    let mut i = start;
    while i < bytes.len() && bytes[i] == delim {
        i += 1;
    }
    i
}

fn normalize_nested_tables(
    table: &mut Table,
    config: &Config,
    unit: &str,
    directives: &crate::directives::DocumentDirectives,
    scope_path: &mut Vec<crate::directives::ScopeStep>,
    saw_content: &mut bool,
) {
    if directives.is_all_disabled(scope_path) {
        return;
    }

    // We need tables sorted by their effective `position()` just like `DocumentMut::fmt`
    // to normalize `table_blank_lines` accurately (implicit parents have position = None).
    let keys = collect_child_table_order(table, false);

    for (_, key, is_aot) in keys {
        scope_path.push(crate::directives::ScopeStep::Key(key.clone()));
        if is_aot {
            if let Some(Item::ArrayOfTables(aot)) = table.get_mut(&key) {
                for (idx, sub) in aot.iter_mut().enumerate() {
                    scope_path.push(crate::directives::ScopeStep::Index(idx));
                    format_visible_table_body(
                        sub,
                        config,
                        unit,
                        directives,
                        scope_path,
                        saw_content,
                    );
                    scope_path.pop();
                }
            }
        } else if let Some(Item::Table(sub)) = table.get_mut(&key) {
            if !(sub.is_implicit() && sub.get_values().is_empty()) {
                format_visible_table_body(sub, config, unit, directives, scope_path, saw_content);
            } else {
                normalize_nested_tables(sub, config, unit, directives, scope_path, saw_content);
            }
        }
        scope_path.pop();
    }
}

fn format_visible_table_body(
    sub: &mut Table,
    config: &Config,
    unit: &str,
    directives: &crate::directives::DocumentDirectives,
    scope_path: &mut Vec<crate::directives::ScopeStep>,
    saw_content: &mut bool,
) {
    let mask = directives.disabled_options(scope_path);
    if mask.is_all() {
        *saw_content = true;
        return;
    }
    normalize_table_header_prefix(sub, config, *saw_content, mask);
    format_table_entries(sub, config, unit, directives, scope_path);
    *saw_content = true;
    normalize_nested_tables(sub, config, unit, directives, scope_path, saw_content);
}

fn normalize_table_header_prefix(
    table: &mut Table,
    config: &Config,
    saw_content: bool,
    mask: DisableMask,
) {
    let keep_leading = mask.contains(FormatterOption::TableBlankLines);
    let keep_comment_blanks = mask.contains(FormatterOption::AllowedBlankLines);
    if keep_leading && keep_comment_blanks {
        return;
    }

    let raw_prefix = table
        .decor()
        .prefix()
        .and_then(|r| r.as_str())
        .map(str::to_owned);

    let prefix = raw_prefix.unwrap_or_else(|| {
        if saw_content {
            "\n".to_owned()
        } else {
            String::new()
        }
    });

    // Separate leading blank lines (before the first non-blank line) from attached comments.
    let mut rest = prefix.as_str();
    let mut leading_newlines = 0usize;
    while let Some(after) = rest.strip_prefix('\n') {
        leading_newlines += 1;
        rest = after;
    }

    let desired_leading = if keep_leading {
        leading_newlines
    } else if !saw_content {
        if rest.is_empty() {
            0
        } else if keep_comment_blanks {
            leading_newlines
        } else {
            leading_newlines.min(config.allowed_blank_lines)
        }
    } else {
        config.table_blank_lines
    };

    let mut new_prefix = "\n".repeat(desired_leading);
    if !rest.is_empty() {
        if keep_comment_blanks {
            new_prefix.push_str(rest);
        } else {
            let capped_rest = cap_blank_lines_in_text(rest, config.allowed_blank_lines);
            new_prefix.push_str(&capped_rest);
        }
    }

    table.decor_mut().set_prefix(new_prefix);
}

fn format_table_entries(
    table: &mut Table,
    config: &Config,
    unit: &str,
    directives: &crate::directives::DocumentDirectives,
    scope_path: &[crate::directives::ScopeStep],
) {
    let mut collected: Vec<EntryInfo> = Vec::new();
    collect_entry_infos(table, &mut Vec::new(), &mut collected);

    // Apply per-entry blank-line normalization and value formatting.
    let mut align_active: Vec<EntryInfo> = Vec::new();
    let align_configured = config.align_entries || config.align_comments;
    for mut info in collected {
        let mut full = scope_path.to_vec();
        for seg in &info.path {
            full.push(crate::directives::ScopeStep::Key(seg.clone()));
        }
        let mask = directives.disabled_options(&full);
        info.align_entries = config.align_entries && !mask.contains(FormatterOption::AlignEntries);
        info.align_comments =
            config.align_comments && !mask.contains(FormatterOption::AlignComments);

        if !mask.is_all() {
            let key_width = visual_width(&info.display_key, config.tab_width);
            let value_prefix_width = key_width + 3; // `key = `
            if let Some((mut key, val)) = get_entry_mut(table, &info.path) {
                if !mask.contains(FormatterOption::AllowedBlankLines)
                    && let Some(p) = key.leaf_decor().prefix().and_then(|r| r.as_str())
                {
                    let capped = cap_entry_prefix_blank_lines(p, config.allowed_blank_lines);
                    key.leaf_decor_mut().set_prefix(capped);
                }
                format_value(val, value_prefix_width, 0, config, unit, mask);
            }
        }

        if align_configured {
            align_active.push(info);
        }
    }

    // Align `=` and/or trailing `#` comments within consecutive groups.
    if align_configured && !align_active.is_empty() {
        align_entry_groups(
            table,
            &align_active,
            config,
            config.align_entries,
            config.align_comments,
        );
    }
}

struct EntryInfo {
    path: Vec<String>,
    display_key: String,
    align_entries: bool,
    align_comments: bool,
}

fn collect_entry_infos(table: &Table, prefix: &mut Vec<String>, out: &mut Vec<EntryInfo>) {
    for (key_str, item) in table.iter() {
        prefix.push(key_str.to_owned());
        match item {
            Item::Table(sub) if sub.is_dotted() => {
                collect_entry_infos(sub, prefix, out);
            }
            Item::Value(_) => {
                let display_key = key_path_display(table, prefix);
                out.push(EntryInfo {
                    path: prefix.clone(),
                    display_key,
                    align_entries: false,
                    align_comments: false,
                });
            }
            _ => {}
        }
        prefix.pop();
    }
}

fn key_path_display(root: &Table, path: &[String]) -> String {
    let mut parts = Vec::with_capacity(path.len());
    let mut cur = root;
    for (i, seg) in path.iter().enumerate() {
        if let Some(k) = cur.key(seg) {
            parts.push(k.display_repr().into_owned());
        } else {
            parts.push(seg.clone());
        }
        if i + 1 < path.len()
            && let Some(Item::Table(sub)) = cur.get(seg)
        {
            cur = sub;
        }
    }
    parts.join(".")
}

fn get_entry_mut<'a>(table: &'a mut Table, path: &[String]) -> Option<(KeyMut<'a>, &'a mut Value)> {
    let mut cur = table;
    for seg in &path[..path.len() - 1] {
        cur = cur.get_mut(seg)?.as_table_mut()?;
    }
    let last = path.last()?;
    let (key, item) = cur.get_key_value_mut(last)?;
    let val = item.as_value_mut()?;
    Some((key, val))
}

fn align_entry_groups(
    table: &mut Table,
    entries: &[EntryInfo],
    config: &Config,
    align_entries: bool,
    align_comments: bool,
) {
    // Re-read post-format single-line widths and group boundaries (formatting may
    // have expanded or collapsed arrays/inline tables).
    struct LiveEntry {
        path: Vec<String>,
        key_width: usize,
        breaks_group: bool,
        is_multiline: bool,
        val_width: usize,
        comment_text: Option<String>,
        align_entries: bool,
        align_comments: bool,
    }

    let mut live = Vec::with_capacity(entries.len());
    for info in entries {
        let Some((key, val)) = get_entry_mut(table, &info.path) else {
            continue;
        };
        let prefix = key
            .leaf_decor()
            .prefix()
            .and_then(|r| r.as_str())
            .unwrap_or("");
        // Any newline in the prefix means either a blank line or a standalone comment line.
        let breaks_group = prefix.contains('\n');
        let suffix = val.decor().suffix().and_then(|r| r.as_str()).unwrap_or("");
        let code_val = strip_decor_from_rendered_value(val);
        let is_multiline = code_val.contains('\n');
        let comment_text = suffix
            .find('#')
            .map(|idx| suffix[idx..].trim_end_matches([' ', '\t']).to_owned());

        live.push(LiveEntry {
            path: info.path.clone(),
            key_width: visual_width(&info.display_key, config.tab_width),
            breaks_group,
            is_multiline,
            val_width: visual_width(&code_val, config.tab_width),
            comment_text,
            align_entries: info.align_entries,
            align_comments: info.align_comments,
        });
    }

    let mut padded_key_widths: Vec<usize> = live.iter().map(|e| e.key_width).collect();

    if align_entries {
        let mut start = 0usize;
        while start < live.len() {
            if !live[start].align_entries {
                start += 1;
                continue;
            }
            let mut end = start + 1;
            while end < live.len() && !live[end].breaks_group && live[end].align_entries {
                end += 1;
            }
            let group = &live[start..end];
            let max_key_width = group.iter().map(|e| e.key_width).max().unwrap_or(0);
            for (offset, e) in group.iter().enumerate() {
                padded_key_widths[start + offset] = max_key_width;
                if let Some((mut key, val)) = get_entry_mut(table, &e.path) {
                    let pad = max_key_width.saturating_sub(e.key_width);
                    key.leaf_decor_mut().set_suffix(" ".repeat(pad + 1));
                    let old_prefix = val.decor().prefix().and_then(|r| r.as_str()).unwrap_or(" ");
                    if old_prefix.trim_matches([' ', '\t']).is_empty() {
                        val.decor_mut().set_prefix(" ");
                    }
                }
            }
            start = end;
        }
    }

    if align_comments {
        let mut start = 0usize;
        while start < live.len() {
            if !live[start].align_comments {
                start += 1;
                continue;
            }
            let mut end = start + 1;
            while end < live.len() && !live[end].breaks_group && live[end].align_comments {
                end += 1;
            }
            let max_code_width = (start..end)
                .filter_map(|idx| {
                    let e = &live[idx];
                    (!e.is_multiline && e.comment_text.is_some())
                        .then(|| padded_key_widths[idx] + 3 + e.val_width)
                })
                .max();

            if let Some(max_code_width) = max_code_width {
                for idx in start..end {
                    let e = &live[idx];
                    if e.is_multiline {
                        continue;
                    }
                    let Some(comment) = &e.comment_text else {
                        continue;
                    };
                    let code_width = padded_key_widths[idx] + 3 + e.val_width;
                    let pad = max_code_width.saturating_sub(code_width);
                    if let Some((_, val)) = get_entry_mut(table, &e.path) {
                        val.decor_mut()
                            .set_suffix(format!("{}{comment}", " ".repeat(pad + 1)));
                    }
                }
            }
            start = end;
        }
    }
}

pub(crate) fn strip_decor_from_rendered_value(val: &Value) -> String {
    let mut cloned = val.clone();
    cloned.decor_mut().clear();
    cloned.to_string()
}

fn format_value(
    val: &mut Value,
    line_prefix_width: usize,
    depth: usize,
    config: &Config,
    unit: &str,
    mask: DisableMask,
) {
    match val {
        Value::Array(arr) => format_array(arr, line_prefix_width, depth, config, unit, mask),
        Value::InlineTable(tbl) => {
            format_inline_table(tbl, line_prefix_width, depth, config, unit, mask)
        }
        _ => {}
    }
}

fn existing_indent_from_prefix(prefix: &str) -> Option<String> {
    let (_, last) = prefix.rsplit_once('\n')?;
    Some(
        last.chars()
            .take_while(|ch| *ch == ' ' || *ch == '\t')
            .collect(),
    )
}

fn existing_array_indent(arr: &Array) -> Option<String> {
    arr.iter().find_map(|elem| {
        elem.decor()
            .prefix()
            .and_then(|r| r.as_str())
            .and_then(existing_indent_from_prefix)
    })
}

fn existing_container_indent(raw_trailing: &str) -> Option<String> {
    existing_indent_from_prefix(raw_trailing)
}

fn mask_skips_container_format(mask: DisableMask, extra: Option<FormatterOption>) -> bool {
    mask.contains(FormatterOption::IndentStyle)
        && mask.contains(FormatterOption::IndentSize)
        && mask.contains(FormatterOption::TabWidth)
        && mask.contains(FormatterOption::MaxLineLength)
        && extra.is_none_or(|option| mask.contains(option))
}

fn format_array(
    arr: &mut Array,
    line_prefix_width: usize,
    depth: usize,
    config: &Config,
    unit: &str,
    mask: DisableMask,
) {
    if mask_skips_container_format(mask, Some(FormatterOption::ArrayTrailingComma)) {
        return;
    }
    if arr.is_empty() {
        arr.set_trailing_comma(false);
        arr.set_trailing("");
        return;
    }

    let had_trailing_comma = arr.trailing_comma();
    let raw_trailing = arr.trailing().as_str().unwrap_or("").to_owned();
    let preserve_indent = mask.contains(FormatterOption::IndentStyle)
        || mask.contains(FormatterOption::IndentSize)
        || mask.contains(FormatterOption::TabWidth);
    let parent_indent = if preserve_indent {
        existing_container_indent(&raw_trailing).unwrap_or_else(|| unit.repeat(depth))
    } else {
        unit.repeat(depth)
    };
    let child_indent = if preserve_indent {
        existing_array_indent(arr).unwrap_or_else(|| unit.repeat(depth + 1))
    } else {
        unit.repeat(depth + 1)
    };
    let child_indent_width = visual_width(&child_indent, config.tab_width);
    let source_multiline = existing_array_indent(arr).is_some() || raw_trailing.contains('\n');

    // Extract comments attached to elements and trailing footer.
    let len = arr.len();
    let comments = extract_array_comments(arr, &raw_trailing);
    let elem_inline_comments = comments.inline;
    let elem_leading_comments = comments.leading;
    let footer_comments = comments.footer;
    let has_comments = comments.has_any;

    let mut has_multiline_child = false;
    for elem in arr.iter() {
        if value_requires_multiline(elem, config, mask) {
            has_multiline_child = true;
            break;
        }
    }

    let single_line_width = if has_comments || has_multiline_child {
        usize::MAX
    } else {
        line_prefix_width + measure_array_single_line(arr, config)
    };

    let line_width_disabled = mask.contains(FormatterOption::MaxLineLength);
    let max_len = config.max_line_length.as_limit();
    let trailing_comma = if mask.contains(FormatterOption::ArrayTrailingComma) {
        had_trailing_comma
    } else {
        config.array_trailing_comma
    };
    let multiline = has_comments
        || has_multiline_child
        || (!line_width_disabled && max_len.is_some_and(|limit| single_line_width > limit))
        || (line_width_disabled && source_multiline)
        || (trailing_comma && had_trailing_comma);

    if !multiline {
        for (i, elem) in arr.iter_mut().enumerate() {
            format_value(elem, 0, depth, config, unit, mask);
            let prefix = if i == 0 { "" } else { " " };
            elem.decor_mut().set_prefix(prefix);
            elem.decor_mut().set_suffix("");
        }
        arr.set_trailing_comma(false);
        arr.set_trailing("");
        return;
    }

    // Format multiline array.
    for (i, elem) in arr.iter_mut().enumerate() {
        format_value(elem, child_indent_width, depth + 1, config, unit, mask);

        let mut prefix = String::new();
        if i > 0
            && let Some(ref prev_inline) = elem_inline_comments[i - 1]
        {
            prefix.push(' ');
            prefix.push_str(prev_inline);
        }
        for comment_line in &elem_leading_comments[i] {
            prefix.push('\n');
            prefix.push_str(&child_indent);
            prefix.push_str(comment_line);
        }
        prefix.push('\n');
        prefix.push_str(&child_indent);

        let is_last = i + 1 == len;
        let suffix = if is_last && !trailing_comma {
            match &elem_inline_comments[i] {
                Some(c) => format!(" {c}"),
                None => String::new(),
            }
        } else {
            String::new()
        };

        elem.decor_mut().set_prefix(prefix);
        elem.decor_mut().set_suffix(suffix);
    }

    arr.set_trailing_comma(trailing_comma);

    let last_inline = if trailing_comma {
        elem_inline_comments[len - 1].as_deref()
    } else {
        None
    };
    arr.set_trailing(build_container_trailing(
        last_inline,
        &footer_comments,
        &child_indent,
        &parent_indent,
    ));
}

fn format_inline_table_single_line(
    tbl: &mut InlineTable,
    depth: usize,
    config: &Config,
    unit: &str,
    mask: DisableMask,
) {
    let len = tbl.len();
    for (i, (mut key, val)) in tbl.iter_mut().enumerate() {
        format_value(val, 0, depth, config, unit, mask);
        key.leaf_decor_mut().set_prefix(" ");
        key.leaf_decor_mut().set_suffix(" ");
        let val_suffix = if i + 1 == len { " " } else { "" };
        val.decor_mut().set_prefix(" ");
        val.decor_mut().set_suffix(val_suffix);
    }
    tbl.set_trailing_comma(false);
    tbl.set_trailing("");
}

fn format_inline_table(
    tbl: &mut InlineTable,
    line_prefix_width: usize,
    depth: usize,
    config: &Config,
    unit: &str,
    mask: DisableMask,
) {
    if mask_skips_container_format(mask, None) {
        return;
    }
    if tbl.is_empty() {
        tbl.set_trailing_comma(false);
        tbl.set_trailing("");
        return;
    }

    // Strict TOML v1.0.0: never emit multiline inline tables or trailing commas.
    if config.toml_version == TomlVersion::V1_0_0 {
        format_inline_table_single_line(tbl, depth, config, unit, mask);
        return;
    }

    let had_trailing_comma = tbl.trailing_comma();
    let raw_trailing = tbl.trailing().as_str().unwrap_or("").to_owned();

    let entries: Vec<(String, String)> = tbl
        .iter()
        .map(|(k, v)| {
            let key_prefix = tbl
                .key(k)
                .and_then(|kk| kk.leaf_decor().prefix())
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .to_owned();
            let val_suffix = v
                .decor()
                .suffix()
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .to_owned();
            (key_prefix, val_suffix)
        })
        .collect();
    let preserve_indent = mask.contains(FormatterOption::IndentStyle)
        || mask.contains(FormatterOption::IndentSize)
        || mask.contains(FormatterOption::TabWidth);
    let source_multiline =
        entries.iter().any(|(prefix, _)| prefix.contains('\n')) || raw_trailing.contains('\n');
    let source_child_indent = entries
        .iter()
        .find_map(|(prefix, _)| existing_indent_from_prefix(prefix));
    let parent_indent = if preserve_indent {
        existing_container_indent(&raw_trailing).unwrap_or_else(|| unit.repeat(depth))
    } else {
        unit.repeat(depth)
    };
    let child_indent = if preserve_indent {
        source_child_indent.unwrap_or_else(|| unit.repeat(depth + 1))
    } else {
        unit.repeat(depth + 1)
    };
    let child_indent_width = visual_width(&child_indent, config.tab_width);
    let len = entries.len();
    let comments = extract_item_comments(entries, &raw_trailing);
    let entry_inline_comments = comments.inline;
    let entry_leading_comments = comments.leading;
    let footer_comments = comments.footer;
    let has_comments = comments.has_any;

    let has_multiline_child = tbl
        .iter()
        .any(|(_, val)| value_requires_multiline(val, config, mask));

    let single_line_width = if has_comments || has_multiline_child {
        usize::MAX
    } else {
        line_prefix_width + measure_inline_table_single_line(tbl, config)
    };

    let line_width_disabled = mask.contains(FormatterOption::MaxLineLength);
    let max_len = config.max_line_length.as_limit();
    let multiline = has_comments
        || has_multiline_child
        || had_trailing_comma
        || (!line_width_disabled && max_len.is_some_and(|limit| single_line_width > limit))
        || (line_width_disabled && source_multiline);

    if !multiline {
        format_inline_table_single_line(tbl, depth, config, unit, mask);
        return;
    }

    for (i, (mut key, val)) in tbl.iter_mut().enumerate() {
        let key_width = visual_width(key.display_repr().as_ref(), config.tab_width);
        format_value(
            val,
            child_indent_width + key_width + 3,
            depth + 1,
            config,
            unit,
            mask,
        );

        let mut prefix = String::new();
        if i > 0
            && let Some(ref prev_inline) = entry_inline_comments[i - 1]
        {
            prefix.push(' ');
            prefix.push_str(prev_inline);
        }
        for comment_line in &entry_leading_comments[i] {
            prefix.push('\n');
            prefix.push_str(&child_indent);
            prefix.push_str(comment_line);
        }
        prefix.push('\n');
        prefix.push_str(&child_indent);

        key.leaf_decor_mut().set_prefix(prefix);
        key.leaf_decor_mut().set_suffix(" ");
        val.decor_mut().set_prefix(" ");
        val.decor_mut().set_suffix("");
    }

    tbl.set_trailing_comma(true);
    tbl.set_trailing(build_container_trailing(
        entry_inline_comments[len - 1].as_deref(),
        &footer_comments,
        &child_indent,
        &parent_indent,
    ));
}

fn value_requires_multiline(val: &Value, config: &Config, mask: DisableMask) -> bool {
    match val {
        Value::String(s) => {
            let repr = s.as_repr().and_then(|r| r.as_raw().as_str()).unwrap_or("");
            repr.contains('\n')
        }
        Value::Array(arr) => {
            if mask.contains(FormatterOption::MaxLineLength)
                && (arr.iter().any(|elem| {
                    elem.decor()
                        .prefix()
                        .and_then(|r| r.as_str())
                        .is_some_and(|s| s.contains('\n'))
                }) || arr.trailing().as_str().is_some_and(|s| s.contains('\n')))
            {
                return true;
            }
            if arr.trailing_comma()
                && (config.array_trailing_comma
                    || mask.contains(FormatterOption::ArrayTrailingComma))
            {
                return true;
            }
            if arr.trailing().as_str().is_some_and(|s| s.contains('#')) {
                return true;
            }
            arr.iter().any(|elem| {
                elem.decor()
                    .prefix()
                    .and_then(|r| r.as_str())
                    .is_some_and(|s| s.contains('#'))
                    || elem
                        .decor()
                        .suffix()
                        .and_then(|r| r.as_str())
                        .is_some_and(|s| s.contains('#'))
                    || value_requires_multiline(elem, config, mask)
            })
        }
        Value::InlineTable(tbl) => {
            if config.toml_version == TomlVersion::V1_0_0 {
                return false;
            }
            if mask.contains(FormatterOption::MaxLineLength)
                && (tbl.iter().any(|(k, _)| {
                    tbl.key(k)
                        .and_then(|kk| kk.leaf_decor().prefix())
                        .and_then(|r| r.as_str())
                        .is_some_and(|s| s.contains('\n'))
                }) || tbl.trailing().as_str().is_some_and(|s| s.contains('\n')))
            {
                return true;
            }
            if tbl.trailing_comma() {
                return true;
            }
            if tbl.trailing().as_str().is_some_and(|s| s.contains('#')) {
                return true;
            }
            tbl.iter().any(|(k, v)| {
                let kd = tbl.key(k).map(Key::leaf_decor);
                kd.is_some_and(|d| {
                    d.prefix()
                        .and_then(|r| r.as_str())
                        .is_some_and(|s| s.contains('#'))
                        || d.suffix()
                            .and_then(|r| r.as_str())
                            .is_some_and(|s| s.contains('#'))
                }) || v
                    .decor()
                    .prefix()
                    .and_then(|r| r.as_str())
                    .is_some_and(|s| s.contains('#'))
                    || v.decor()
                        .suffix()
                        .and_then(|r| r.as_str())
                        .is_some_and(|s| s.contains('#'))
                    || value_requires_multiline(v, config, mask)
            })
        }
        _ => false,
    }
}

pub(crate) fn value_single_line_repr(val: &Value) -> Option<String> {
    match val {
        Value::Array(arr) => {
            let mut parts = Vec::with_capacity(arr.len());
            for elem in arr.iter() {
                parts.push(value_single_line_repr(elem)?);
            }
            Some(format!("[{}]", parts.join(", ")))
        }
        Value::InlineTable(tbl) => {
            if tbl.is_empty() {
                return Some("{}".to_owned());
            }
            let mut parts = Vec::with_capacity(tbl.len());
            for (k, v) in tbl.iter() {
                let key_repr = tbl
                    .key(k)
                    .map(|kk| kk.display_repr().into_owned())
                    .unwrap_or_else(|| k.to_owned());
                parts.push(format!("{key_repr} = {}", value_single_line_repr(v)?));
            }
            Some(format!("{{ {} }}", parts.join(", ")))
        }
        _ => {
            let s = strip_decor_from_rendered_value(val);
            if s.contains('\n') { None } else { Some(s) }
        }
    }
}

fn measure_array_single_line(arr: &Array, config: &Config) -> usize {
    value_single_line_repr(&Value::Array(arr.clone()))
        .map(|s| visual_width(&s, config.tab_width))
        .unwrap_or(usize::MAX)
}

fn measure_inline_table_single_line(tbl: &InlineTable, config: &Config) -> usize {
    value_single_line_repr(&Value::InlineTable(tbl.clone()))
        .map(|s| visual_width(&s, config.tab_width))
        .unwrap_or(usize::MAX)
}

pub(crate) fn split_decor_comments(raw: &str) -> (Option<String>, Vec<String>) {
    let mut lines = raw.split('\n');
    let first = lines.next().unwrap_or("");
    let inline = first
        .find('#')
        .map(|idx| first[idx..].trim_end_matches([' ', '\t']).to_owned());
    let mut leading = Vec::new();
    for line in lines {
        if let Some(idx) = line.find('#') {
            leading.push(line[idx..].trim_end_matches([' ', '\t']).to_owned());
        }
    }
    (inline, leading)
}

fn cap_entry_prefix_blank_lines(text: &str, max_blank: usize) -> String {
    let mut rest = text;
    let mut leading_newlines = 0usize;
    while let Some(after) = rest.strip_prefix('\n') {
        leading_newlines += 1;
        rest = after;
    }
    let mut out = "\n".repeat(leading_newlines.min(max_blank));
    out.push_str(&cap_blank_lines_in_text(rest, max_blank));
    out
}

fn cap_blank_lines_in_text(text: &str, max_blank: usize) -> String {
    let mut out = String::with_capacity(text.len());
    let mut consecutive_newlines = 0usize;
    let max_newlines = max_blank + 1;

    for ch in text.chars() {
        if ch == '\n' {
            consecutive_newlines += 1;
            if consecutive_newlines <= max_newlines {
                out.push('\n');
            }
        } else {
            if !matches!(ch, ' ' | '\t') {
                consecutive_newlines = 0;
            }
            out.push(ch);
        }
    }
    out
}

fn trim_trailing_ws_outside_multiline_strings(input: &str) -> String {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Normal,
        Basic,
        MultilineBasic,
        Literal,
        MultilineLiteral,
    }

    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut state = State::Normal;
    let mut i = 0usize;

    while i < bytes.len() {
        let ch = input[i..].chars().next().unwrap();
        let ch_len = ch.len_utf8();

        match state {
            State::Normal => {
                if ch == '\n' {
                    let trimmed = out.trim_end_matches([' ', '\t']).len();
                    out.truncate(trimmed);
                    out.push('\n');
                    i += 1;
                    continue;
                }
                if bytes[i..].starts_with(b"\"\"\"") {
                    out.push_str("\"\"\"");
                    i += 3;
                    state = State::MultilineBasic;
                    continue;
                }
                if ch == '"' {
                    out.push('"');
                    i += 1;
                    state = State::Basic;
                    continue;
                }
                if bytes[i..].starts_with(b"'''") {
                    out.push_str("'''");
                    i += 3;
                    state = State::MultilineLiteral;
                    continue;
                }
                if ch == '\'' {
                    out.push('\'');
                    i += 1;
                    state = State::Literal;
                    continue;
                }
                if ch == '#' {
                    while i < bytes.len() && bytes[i] != b'\n' {
                        let c = input[i..].chars().next().unwrap();
                        out.push(c);
                        i += c.len_utf8();
                    }
                    continue;
                }
                out.push(ch);
                i += ch_len;
            }
            State::Basic => {
                out.push(ch);
                i += ch_len;
                if ch == '\\' && i < bytes.len() {
                    let next = input[i..].chars().next().unwrap();
                    out.push(next);
                    i += next.len_utf8();
                } else if ch == '"' {
                    state = State::Normal;
                }
            }
            State::MultilineBasic => {
                if ch == '\\' {
                    out.push(ch);
                    i += ch_len;
                    if i < bytes.len() {
                        let next = input[i..].chars().next().unwrap();
                        out.push(next);
                        i += next.len_utf8();
                    }
                } else if bytes[i..].starts_with(b"\"\"\"") {
                    while i < bytes.len() && bytes[i] == b'"' {
                        out.push('"');
                        i += 1;
                    }
                    state = State::Normal;
                } else {
                    out.push(ch);
                    i += ch_len;
                }
            }
            State::Literal => {
                out.push(ch);
                i += ch_len;
                if ch == '\'' {
                    state = State::Normal;
                }
            }
            State::MultilineLiteral => {
                if bytes[i..].starts_with(b"'''") {
                    while i < bytes.len() && bytes[i] == b'\'' {
                        out.push('\'');
                        i += 1;
                    }
                    state = State::Normal;
                } else {
                    out.push(ch);
                    i += ch_len;
                }
            }
        }
    }

    if state == State::Normal {
        let trimmed = out.trim_end_matches([' ', '\t']).len();
        out.truncate(trimmed);
    }

    out
}

fn apply_final_newline(mut output: String, insert_final_newline: bool) -> String {
    if output.is_empty() {
        return output;
    }
    while output.ends_with('\n') {
        output.pop();
    }
    if output.is_empty() {
        return output;
    }
    if insert_final_newline {
        output.push('\n');
    }
    output
}

fn validate_v1_0(input: &str, doc: &DocumentMut) -> Result<(), &'static str> {
    validate_v1_0_syntax(input)?;
    validate_v1_0_table(doc.as_table())
}

fn validate_v1_0_syntax(input: &str) -> Result<(), &'static str> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Normal,
        Basic,
        MultilineBasic,
        Literal,
        MultilineLiteral,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Container {
        InlineTable,
        Array,
    }

    let bytes = input.as_bytes();
    let mut i = 0;
    let mut state = State::Normal;
    let mut containers: Vec<Container> = Vec::new();

    while i < bytes.len() {
        match state {
            State::Normal => match bytes[i] {
                b'#' => {
                    while i < bytes.len() && bytes[i] != b'\n' {
                        i += 1;
                    }
                }
                b'"' => {
                    if bytes[i..].starts_with(b"\"\"\"") {
                        state = State::MultilineBasic;
                        i += 3;
                    } else {
                        state = State::Basic;
                        i += 1;
                    }
                }
                b'\'' => {
                    if bytes[i..].starts_with(b"'''") {
                        state = State::MultilineLiteral;
                        i += 3;
                    } else {
                        state = State::Literal;
                        i += 1;
                    }
                }
                b'{' => {
                    containers.push(Container::InlineTable);
                    i += 1;
                }
                b'}' => {
                    containers.pop();
                    i += 1;
                }
                b'[' => {
                    containers.push(Container::Array);
                    i += 1;
                }
                b']' => {
                    containers.pop();
                    i += 1;
                }
                b'\n' if containers.last() == Some(&Container::InlineTable) => {
                    return Err("multiline inline tables are not allowed in TOML v1.0.0");
                }
                b',' if containers.last() == Some(&Container::InlineTable) => {
                    if is_trailing_comma(&bytes[i + 1..]) {
                        return Err(
                            "trailing commas in inline tables are not allowed in TOML v1.0.0",
                        );
                    }
                    i += 1;
                }
                _ => i += 1,
            },
            State::Basic => match bytes[i] {
                b'\\' => i = check_v1_0_escape(bytes, i)?,
                b'"' => {
                    state = State::Normal;
                    i += 1;
                }
                _ => i += 1,
            },
            State::MultilineBasic => match bytes[i] {
                b'\\' => i = check_v1_0_escape(bytes, i)?,
                b'"' if bytes[i..].starts_with(b"\"\"\"") => {
                    i = advance_repeated_delim(bytes, i, b'"');
                    state = State::Normal;
                }
                _ => i += 1,
            },
            State::Literal => {
                let (next_i, closed) = step_literal_byte(bytes, i, false);
                i = next_i;
                if closed {
                    state = State::Normal;
                }
            }
            State::MultilineLiteral => {
                let (next_i, closed) = step_literal_byte(bytes, i, true);
                i = next_i;
                if closed {
                    state = State::Normal;
                }
            }
        }
    }

    Ok(())
}

fn check_v1_0_escape(bytes: &[u8], i: usize) -> Result<usize, &'static str> {
    if let Some(&esc) = bytes.get(i + 1) {
        match esc {
            b'e' => Err("escape sequence \\e is not allowed in TOML v1.0.0"),
            b'x' => Err("escape sequence \\xHH is not allowed in TOML v1.0.0"),
            _ => Ok(i + 2),
        }
    } else {
        Ok(i + 1)
    }
}

fn is_trailing_comma(rest: &[u8]) -> bool {
    let mut i = 0;
    while i < rest.len() {
        match rest[i] {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            b'#' => {
                while i < rest.len() && rest[i] != b'\n' {
                    i += 1;
                }
            }
            b'}' => return true,
            _ => return false,
        }
    }
    false
}

fn validate_v1_0_table(table: &Table) -> Result<(), &'static str> {
    for (_, item) in table.iter() {
        match item {
            Item::Value(value) => validate_v1_0_value(value)?,
            Item::Table(sub) => validate_v1_0_table(sub)?,
            Item::ArrayOfTables(aot) => {
                for sub in aot.iter() {
                    validate_v1_0_table(sub)?;
                }
            }
            Item::None => {}
        }
    }
    Ok(())
}

fn validate_v1_0_value(value: &Value) -> Result<(), &'static str> {
    match value {
        Value::Datetime(dt) => {
            if let Some(time) = dt.value().time
                && time.second.is_none()
            {
                return Err("times without seconds are not allowed in TOML v1.0.0");
            }
        }
        Value::Array(arr) => {
            for item in arr.iter() {
                validate_v1_0_value(item)?;
            }
        }
        Value::InlineTable(tbl) => {
            for (_, item) in tbl.iter() {
                validate_v1_0_value(item)?;
            }
        }
        _ => {}
    }
    Ok(())
}
