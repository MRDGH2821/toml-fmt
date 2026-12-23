use std::ffi::OsStr;
use std::fmt::Write as _;
use std::io::{self, IsTerminal};

const CONTEXT_LINES: usize = 3;
const MAX_LCS_CELLS: usize = 4_000_000;

const ANSI_RESET: &str = "\x1b[0m";
const ANSI_BOLD: &str = "\x1b[1m";
const ANSI_RED: &str = "\x1b[31m";
const ANSI_GREEN: &str = "\x1b[32m";
const ANSI_CYAN: &str = "\x1b[36m";

pub fn should_use_color(is_tty: bool, no_color: Option<&OsStr>, term: Option<&OsStr>) -> bool {
    if !is_tty {
        return false;
    }
    if no_color.is_some_and(|v| !v.is_empty()) {
        return false;
    }
    if term.is_some_and(|v| v == "dumb") {
        return false;
    }
    true
}

pub fn stdout_color_enabled() -> bool {
    should_use_color(
        io::stdout().is_terminal(),
        std::env::var_os("NO_COLOR").as_deref(),
        std::env::var_os("TERM").as_deref(),
    )
}

pub fn stderr_color_enabled() -> bool {
    should_use_color(
        io::stderr().is_terminal(),
        std::env::var_os("NO_COLOR").as_deref(),
        std::env::var_os("TERM").as_deref(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Line<'a> {
    text: &'a str,
    has_newline: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op<'a> {
    Equal(Line<'a>),
    Delete(Line<'a>),
    Insert(Line<'a>),
}

fn split_lines(input: &str) -> Vec<Line<'_>> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let mut rest = input;
    while !rest.is_empty() {
        if let Some(pos) = rest.find('\n') {
            lines.push(Line {
                text: &rest[..pos],
                has_newline: true,
            });
            rest = &rest[pos + 1..];
        } else {
            lines.push(Line {
                text: rest,
                has_newline: false,
            });
            break;
        }
    }
    lines
}

fn compute_ops<'a>(old: &[Line<'a>], new: &[Line<'a>]) -> Vec<Op<'a>> {
    let mut prefix = 0;
    while prefix < old.len() && prefix < new.len() && old[prefix] == new[prefix] {
        prefix += 1;
    }

    let mut suffix = 0;
    while suffix < old.len() - prefix
        && suffix < new.len() - prefix
        && old[old.len() - 1 - suffix] == new[new.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let old_mid = &old[prefix..old.len() - suffix];
    let new_mid = &new[prefix..new.len() - suffix];

    let mut ops = Vec::with_capacity(old.len() + new.len());
    for &line in &old[..prefix] {
        ops.push(Op::Equal(line));
    }

    if old_mid.len().saturating_mul(new_mid.len()) > MAX_LCS_CELLS {
        for &line in old_mid {
            ops.push(Op::Delete(line));
        }
        for &line in new_mid {
            ops.push(Op::Insert(line));
        }
    } else {
        let m = old_mid.len();
        let n = new_mid.len();
        let stride = n + 1;
        let mut dp = vec![0usize; (m + 1) * stride];

        for i in (0..m).rev() {
            for j in (0..n).rev() {
                dp[i * stride + j] = if old_mid[i] == new_mid[j] {
                    dp[(i + 1) * stride + (j + 1)] + 1
                } else {
                    dp[(i + 1) * stride + j].max(dp[i * stride + (j + 1)])
                };
            }
        }

        let mut i = 0;
        let mut j = 0;
        while i < m && j < n {
            if old_mid[i] == new_mid[j] {
                ops.push(Op::Equal(old_mid[i]));
                i += 1;
                j += 1;
            } else if dp[(i + 1) * stride + j] >= dp[i * stride + (j + 1)] {
                ops.push(Op::Delete(old_mid[i]));
                i += 1;
            } else {
                ops.push(Op::Insert(new_mid[j]));
                j += 1;
            }
        }
        while i < m {
            ops.push(Op::Delete(old_mid[i]));
            i += 1;
        }
        while j < n {
            ops.push(Op::Insert(new_mid[j]));
            j += 1;
        }
    }

    for &line in &old[old.len() - suffix..] {
        ops.push(Op::Equal(line));
    }

    ops
}

fn push_styled(out: &mut String, text: &str, color: &str, use_color: bool) {
    if use_color {
        out.push_str(color);
        out.push_str(text);
        out.push_str(ANSI_RESET);
    } else {
        out.push_str(text);
    }
    out.push('\n');
}

fn push_diff_line(out: &mut String, prefix: char, line: Line<'_>, color: &str, use_color: bool) {
    if use_color && !color.is_empty() {
        out.push_str(color);
        out.push(prefix);
        out.push_str(line.text);
        out.push_str(ANSI_RESET);
    } else {
        out.push(prefix);
        out.push_str(line.text);
    }
    out.push('\n');
    if !line.has_newline {
        out.push_str("\\ No newline at end of file\n");
    }
}

pub fn unified_diff(label: &str, original: &str, formatted: &str, use_color: bool) -> String {
    if original == formatted {
        return String::new();
    }

    let old_lines = split_lines(original);
    let new_lines = split_lines(formatted);
    let ops = compute_ops(&old_lines, &new_lines);

    let (old_header, new_header) = if label == "<stdin>" {
        ("--- <stdin>".to_owned(), "+++ <stdin>".to_owned())
    } else {
        (format!("--- a/{label}"), format!("+++ b/{label}"))
    };

    let mut out = String::new();
    push_styled(&mut out, &old_header, ANSI_BOLD, use_color);
    push_styled(&mut out, &new_header, ANSI_BOLD, use_color);

    // Track 0-based line indices before each op.
    let mut old_pos = Vec::with_capacity(ops.len());
    let mut new_pos = Vec::with_capacity(ops.len());
    let mut oi = 0usize;
    let mut ni = 0usize;
    for op in &ops {
        old_pos.push(oi);
        new_pos.push(ni);
        match op {
            Op::Equal(_) => {
                oi += 1;
                ni += 1;
            }
            Op::Delete(_) => oi += 1,
            Op::Insert(_) => ni += 1,
        }
    }

    let changed: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter_map(|(idx, op)| (!matches!(op, Op::Equal(_))).then_some(idx))
        .collect();

    let mut group_idx = 0;
    while group_idx < changed.len() {
        let start_op = changed[group_idx].saturating_sub(CONTEXT_LINES);
        let mut end_changed = changed[group_idx];
        group_idx += 1;
        while group_idx < changed.len() && changed[group_idx] <= end_changed + CONTEXT_LINES * 2 + 1
        {
            end_changed = changed[group_idx];
            group_idx += 1;
        }
        let end_op = (end_changed + CONTEXT_LINES + 1).min(ops.len());

        let old_count = ops[start_op..end_op]
            .iter()
            .filter(|op| matches!(op, Op::Equal(_) | Op::Delete(_)))
            .count();
        let new_count = ops[start_op..end_op]
            .iter()
            .filter(|op| matches!(op, Op::Equal(_) | Op::Insert(_)))
            .count();

        let old_start = if old_count == 0 {
            old_pos[start_op]
        } else {
            old_pos[start_op] + 1
        };
        let new_start = if new_count == 0 {
            new_pos[start_op]
        } else {
            new_pos[start_op] + 1
        };

        let mut hunk_header = String::new();
        let _ = write!(
            hunk_header,
            "@@ -{old_start},{old_count} +{new_start},{new_count} @@"
        );
        push_styled(&mut out, &hunk_header, ANSI_CYAN, use_color);

        for &op in &ops[start_op..end_op] {
            match op {
                Op::Equal(line) => push_diff_line(&mut out, ' ', line, "", use_color),
                Op::Delete(line) => push_diff_line(&mut out, '-', line, ANSI_RED, use_color),
                Op::Insert(line) => push_diff_line(&mut out, '+', line, ANSI_GREEN, use_color),
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_detection_respects_tty_no_color_and_dumb_term() {
        assert!(should_use_color(
            true,
            None,
            Some(OsStr::new("xterm-256color"))
        ));
        assert!(should_use_color(true, Some(OsStr::new("")), None));
        assert!(!should_use_color(false, None, None));
        assert!(!should_use_color(true, Some(OsStr::new("1")), None));
        assert!(!should_use_color(true, None, Some(OsStr::new("dumb"))));
    }

    #[test]
    fn unified_diff_colorizes_when_enabled() {
        let diff = unified_diff("sample.toml", "a = 1\n", "a = 2\n", true);
        assert!(diff.contains(ANSI_BOLD));
        assert!(diff.contains(ANSI_CYAN));
        assert!(diff.contains(ANSI_RED));
        assert!(diff.contains(ANSI_GREEN));
        assert!(diff.contains(ANSI_RESET));
    }

    #[test]
    fn unified_diff_handles_empty_input_and_insertion() {
        assert_eq!(unified_diff("a.toml", "", "", false), "");
        let diff = unified_diff("a.toml", "", "a = 1\n", false);
        assert!(diff.contains("@@ -0,0 +1,1 @@"), "got: {diff:?}");
        assert!(diff.contains("+a = 1\n"), "got: {diff:?}");
    }
}
