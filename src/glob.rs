use std::path::Path;

use crate::config::abs_path;
use crate::editorconfig::match_glob;

/// Return whether a single file path or glob pattern matches `target_path`.
///
/// - `target_path == None` (stdin) never matches.
/// - Patterns containing `/` resolve relative to `base_dir` (the config file's directory,
///   or the parent of `.config/` for `.config/toml-fmt.toml`).
/// - Patterns without `/` match the target file's basename.
/// - Leading `./` or `/` is stripped from the pattern before matching.
pub(crate) fn pattern_matches_file(
    raw_pattern: &str,
    base_dir: Option<&Path>,
    target_path: Option<&Path>,
) -> bool {
    let Some(target_path) = target_path else {
        return false;
    };
    let pat = raw_pattern
        .strip_prefix("./")
        .or_else(|| raw_pattern.strip_prefix('/'))
        .unwrap_or(raw_pattern);
    if pat.is_empty() {
        return false;
    }

    let abs_target = abs_path(target_path);
    let target = if pat.contains('/') {
        let Some(base) = base_dir else {
            return false;
        };
        let Ok(rel) = abs_target.strip_prefix(base) else {
            return false;
        };
        rel.components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/")
    } else {
        abs_target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };

    match_glob_allowing_zero_dirs(pat, &target)
}

/// Match `pattern` against `target`, allowing each `**/` segment to match zero directories.
pub(crate) fn match_glob_allowing_zero_dirs(pattern: &str, target: &str) -> bool {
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
