use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{ConfigError, EndOfLine, IndentStyle, PartialConfig};

#[derive(Debug, Default)]
struct RawEditorConfig {
    indent_style: Option<IndentStyle>,
    indent_size: Option<IndentSize>,
    tab_width: Option<usize>,
    end_of_line: Option<EndOfLine>,
    insert_final_newline: Option<bool>,
    trim_trailing_whitespace: Option<bool>,
    max_line_length: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
enum IndentSize {
    Spaces(usize),
    Tab,
}

/// Discover and resolve `.editorconfig` properties applicable to `target_path`.
///
/// Walks upward from `target_path`'s parent directory, stopping when a file sets
/// `root = true` in its preamble, then applies matching sections from outermost
/// ancestor to closest directory. Bare `cr` line endings are ignored because CR
/// is not a valid TOML newline.
pub fn resolve_editorconfig(target_path: &Path) -> Result<PartialConfig, ConfigError> {
    let abs_target = if target_path.is_absolute() {
        target_path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(target_path))
            .unwrap_or_else(|_| target_path.to_path_buf())
    };

    let Some(start_dir) = abs_target.parent() else {
        return Ok(PartialConfig::default());
    };

    let mut chain: Vec<(PathBuf, String)> = Vec::new();
    for dir in start_dir.ancestors() {
        let candidate = dir.join(".editorconfig");
        if candidate.is_file() {
            let text = fs::read_to_string(&candidate).map_err(|err| ConfigError {
                message: format!("{}: {err}", candidate.display()),
            })?;
            let is_root = is_root_editorconfig(&text);
            chain.push((dir.to_path_buf(), text));
            if is_root {
                break;
            }
        }
    }

    // Apply outermost -> innermost so closer files override parent files and
    // `unset` clears inherited properties cleanly.
    let mut raw = RawEditorConfig::default();
    for (dir, text) in chain.iter().rev() {
        let Ok(rel) = abs_target.strip_prefix(dir) else {
            continue;
        };
        let rel_str = path_to_slash_string(rel);
        let file_name = abs_target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        apply_editorconfig_text(text, &rel_str, &file_name, &mut raw);
    }

    Ok(raw_to_partial(raw))
}

fn raw_to_partial(raw: RawEditorConfig) -> PartialConfig {
    let indent_width = match raw.indent_size {
        Some(IndentSize::Spaces(n)) => Some(n),
        Some(IndentSize::Tab) => raw.tab_width,
        None => {
            if raw.indent_style == Some(IndentStyle::Tab) {
                raw.tab_width
            } else {
                None
            }
        }
    };

    PartialConfig {
        toml_version: None,
        indent_style: raw.indent_style,
        indent_width,
        line_width: raw.max_line_length,
        end_of_line: raw.end_of_line,
        insert_final_newline: raw.insert_final_newline,
        array_trailing_comma: None,
        table_blank_lines: None,
        allowed_blank_lines: None,
        align_entries: None,
        align_comments: None,
        trim_trailing_whitespace: raw.trim_trailing_whitespace,
        quote_keys: None,
        quote_style: None,
    }
}

fn strip_utf8_bom(text: &str) -> &str {
    if text.as_bytes().starts_with(&[0xEF, 0xBB, 0xBF]) {
        &text[3..]
    } else {
        text
    }
}

fn is_root_editorconfig(text: &str) -> bool {
    let text = strip_utf8_bom(text);
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            break;
        }
        if let Some((k, v)) = trimmed.split_once('=')
            && k.trim().eq_ignore_ascii_case("root")
        {
            return v.trim().eq_ignore_ascii_case("true");
        }
    }
    false
}

fn apply_editorconfig_text(text: &str, rel_path: &str, file_name: &str, raw: &mut RawEditorConfig) {
    let text = strip_utf8_bom(text);
    let mut section_matches = false;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if let Some(pattern) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section_matches = match_section(pattern, rel_path, file_name);
            continue;
        }
        if !section_matches {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim().to_ascii_lowercase();
        apply_property(&key, &value, raw);
    }
}

fn apply_property(key: &str, value: &str, raw: &mut RawEditorConfig) {
    let is_unset = value == "unset";
    match key {
        "indent_style" => {
            if is_unset {
                raw.indent_style = None;
            } else {
                match value {
                    "space" => raw.indent_style = Some(IndentStyle::Space),
                    "tab" => raw.indent_style = Some(IndentStyle::Tab),
                    _ => {}
                }
            }
        }
        "indent_size" => {
            if is_unset {
                raw.indent_size = None;
            } else if value == "tab" {
                raw.indent_size = Some(IndentSize::Tab);
            } else if let Ok(n) = value.parse::<usize>()
                && n > 0
            {
                raw.indent_size = Some(IndentSize::Spaces(n));
            }
        }
        "tab_width" => {
            if is_unset {
                raw.tab_width = None;
            } else if let Ok(n) = value.parse::<usize>()
                && n > 0
            {
                raw.tab_width = Some(n);
            }
        }
        "end_of_line" => {
            if is_unset {
                raw.end_of_line = None;
            } else {
                match value {
                    "lf" => raw.end_of_line = Some(EndOfLine::Lf),
                    "crlf" => raw.end_of_line = Some(EndOfLine::Crlf),
                    // Bare CR is invalid in TOML and intentionally ignored.
                    "cr" => {}
                    _ => {}
                }
            }
        }
        "insert_final_newline" => {
            if is_unset {
                raw.insert_final_newline = None;
            } else {
                match value {
                    "true" => raw.insert_final_newline = Some(true),
                    "false" => raw.insert_final_newline = Some(false),
                    _ => {}
                }
            }
        }
        "trim_trailing_whitespace" => {
            if is_unset {
                raw.trim_trailing_whitespace = None;
            } else {
                match value {
                    "true" => raw.trim_trailing_whitespace = Some(true),
                    "false" => raw.trim_trailing_whitespace = Some(false),
                    _ => {}
                }
            }
        }
        "max_line_length" => {
            if is_unset || value == "off" {
                raw.max_line_length = None;
            } else if let Ok(n) = value.parse::<usize>()
                && n > 0
            {
                raw.max_line_length = Some(n);
            }
        }
        _ => {}
    }
}

fn path_to_slash_string(path: &Path) -> String {
    path.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn match_section(pattern: &str, rel_path: &str, file_name: &str) -> bool {
    let target = if pattern.contains('/') {
        rel_path
    } else {
        file_name
    };
    let normalized = pattern.strip_prefix('/').unwrap_or(pattern);
    let pat_chars: Vec<char> = normalized.chars().collect();
    let tgt_chars: Vec<char> = target.chars().collect();
    match_glob(&pat_chars, &tgt_chars)
}

fn match_glob(pat: &[char], text: &[char]) -> bool {
    match_glob_at(pat, 0, text, 0)
}

fn match_glob_at(pat: &[char], pi: usize, text: &[char], ti: usize) -> bool {
    if pi == pat.len() {
        return ti == text.len();
    }

    match pat[pi] {
        '\\' => {
            if pi + 1 < pat.len() && ti < text.len() && pat[pi + 1] == text[ti] {
                match_glob_at(pat, pi + 2, text, ti + 1)
            } else {
                false
            }
        }
        '*' => {
            if pi + 1 < pat.len() && pat[pi + 1] == '*' {
                let mut next_pi = pi + 2;
                while next_pi < pat.len() && pat[next_pi] == '*' {
                    next_pi += 1;
                }
                for next_ti in ti..=text.len() {
                    if match_glob_at(pat, next_pi, text, next_ti) {
                        return true;
                    }
                }
                false
            } else {
                for next_ti in ti..=text.len() {
                    if match_glob_at(pat, pi + 1, text, next_ti) {
                        return true;
                    }
                    if next_ti < text.len() && text[next_ti] == '/' {
                        break;
                    }
                }
                false
            }
        }
        '?' => ti < text.len() && text[ti] != '/' && match_glob_at(pat, pi + 1, text, ti + 1),
        '[' => {
            if ti >= text.len() || text[ti] == '/' {
                return false;
            }
            if let Some((matched, next_pi)) = match_char_class(pat, pi, text[ti]) {
                matched && match_glob_at(pat, next_pi, text, ti + 1)
            } else {
                text[ti] == '[' && match_glob_at(pat, pi + 1, text, ti + 1)
            }
        }
        '{' => {
            if let Some((alternatives, next_pi)) = expand_braces(pat, pi) {
                let rest = &pat[next_pi..];
                for alt in alternatives {
                    let mut combined = alt;
                    combined.extend_from_slice(rest);
                    if match_glob(&combined, &text[ti..]) {
                        return true;
                    }
                }
                false
            } else {
                ti < text.len() && text[ti] == '{' && match_glob_at(pat, pi + 1, text, ti + 1)
            }
        }
        c => ti < text.len() && text[ti] == c && match_glob_at(pat, pi + 1, text, ti + 1),
    }
}

fn match_char_class(pat: &[char], start: usize, ch: char) -> Option<(bool, usize)> {
    let mut i = start + 1;
    if i >= pat.len() {
        return None;
    }
    let negated = pat[i] == '!';
    if negated {
        i += 1;
    }
    let mut matched = false;
    let mut first = true;
    while i < pat.len() {
        if pat[i] == ']' && !first {
            return Some((if negated { !matched } else { matched }, i + 1));
        }
        first = false;
        let c = if pat[i] == '\\' && i + 1 < pat.len() {
            i += 1;
            pat[i]
        } else {
            pat[i]
        };
        if i + 2 < pat.len() && pat[i + 1] == '-' && pat[i + 2] != ']' {
            let end_idx = if pat[i + 2] == '\\' && i + 3 < pat.len() {
                i + 3
            } else {
                i + 2
            };
            let end_c = pat[end_idx];
            if c <= ch && ch <= end_c {
                matched = true;
            }
            i = end_idx + 1;
        } else {
            if c == ch {
                matched = true;
            }
            i += 1;
        }
    }
    None
}

fn expand_braces(pat: &[char], start: usize) -> Option<(Vec<Vec<char>>, usize)> {
    let mut depth = 0usize;
    let mut i = start;
    let mut parts: Vec<Vec<char>> = Vec::new();
    let mut current: Vec<char> = Vec::new();
    let mut has_comma = false;

    while i < pat.len() {
        match pat[i] {
            '\\' if i + 1 < pat.len() => {
                if depth > 0 {
                    current.push('\\');
                    current.push(pat[i + 1]);
                }
                i += 2;
            }
            '{' => {
                if depth > 0 {
                    current.push('{');
                }
                depth += 1;
                i += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    parts.push(current);
                    if has_comma {
                        return Some((parts, i + 1));
                    }
                    if parts.len() == 1
                        && let Some(range) = parse_numeric_range(&parts[0])
                    {
                        return Some((range, i + 1));
                    }
                    return None;
                }
                current.push('}');
                i += 1;
            }
            ',' if depth == 1 => {
                has_comma = true;
                parts.push(std::mem::take(&mut current));
                i += 1;
            }
            c => {
                current.push(c);
                i += 1;
            }
        }
    }
    None
}

fn parse_numeric_range(chars: &[char]) -> Option<Vec<Vec<char>>> {
    let s: String = chars.iter().collect();
    let (lhs, rhs) = s.split_once("..")?;
    let a = lhs.parse::<i64>().ok()?;
    let b = rhs.parse::<i64>().ok()?;
    if a.abs_diff(b) > 10_000 {
        return None;
    }
    let width = if (lhs.starts_with('0') && lhs.len() > 1)
        || (lhs.starts_with("-0") && lhs.len() > 2)
        || (rhs.starts_with('0') && rhs.len() > 1)
        || (rhs.starts_with("-0") && rhs.len() > 2)
    {
        lhs.len().max(rhs.len())
    } else {
        0
    };
    let mut out = Vec::new();
    let step: i64 = if a <= b { 1 } else { -1 };
    let mut n = a;
    loop {
        let formatted = if width > 0 {
            format!("{n:0width$}")
        } else {
            n.to_string()
        };
        out.push(formatted.chars().collect());
        if n == b {
            break;
        }
        n += step;
    }
    Some(out)
}
