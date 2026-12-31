use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Table, Value};
use toml_fmt::config::{find_project_config, xdg_config_path};
use toml_fmt::file_is_ignored;

use crate::atomic::write_file_atomically;
use crate::walk::{DiscoveredItem, discover_inputs};

const MOVES: [(&str, &str); 5] = [
    ("sort_keys", "keys"),
    ("sort_tables", "tables"),
    ("sort_arrays", "arrays"),
    ("sort_inline_tables", "inline_tables"),
    ("sort_method", "method"),
];

const DIRECTIVE_RENAMES: [(&str, &str); 7] = [
    ("sort_keys", "sort.keys"),
    ("sort_tables", "sort.tables"),
    ("sort_arrays", "sort.arrays"),
    ("sort_inline_tables", "sort.inline_tables"),
    ("sort_method", "sort.method"),
    ("table_keys_order", "sort.table_keys_order"),
    ("array_tables_order", "sort.array_tables_order"),
];

pub fn run(
    write: bool,
    explicit: Option<&Path>,
    xdg: bool,
    paths: &[PathBuf],
    stdout: &mut impl Write,
) -> Result<(), String> {
    if paths.iter().any(|path| path.as_os_str() == "-") {
        return Err("migrate does not read stdin; pass TOML file or directory paths".to_owned());
    }

    let mut wrote_any = false;
    if paths.is_empty() || explicit.is_some() || xdg {
        migrate_config(write, explicit, xdg, stdout)?;
        wrote_any = true;
    }
    if !paths.is_empty() {
        migrate_paths(write, paths, explicit, stdout)?;
        wrote_any = true;
    }
    if !wrote_any {
        migrate_config(write, explicit, xdg, stdout)?;
    }
    Ok(())
}

fn migrate_config(
    write: bool,
    explicit: Option<&Path>,
    xdg: bool,
    stdout: &mut impl Write,
) -> Result<(), String> {
    let path = resolve_target(explicit, xdg)?;
    let original = fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    let mut doc: DocumentMut = original
        .parse()
        .map_err(|err| format!("{}: invalid TOML config: {err}", path.display()))?;

    let mut changes = Vec::new();
    migrate_document(&mut doc, &mut changes).map_err(|msg| format!("{}: {msg}", path.display()))?;

    if changes.is_empty() {
        writeln!(stdout, "{}: no flat sort_* keys to migrate", path.display())
            .map_err(|err| format!("stdout: {err}"))?;
        return Ok(());
    }

    for change in &changes {
        writeln!(stdout, "{}: {change}", path.display()).map_err(|err| format!("stdout: {err}"))?;
    }

    if !write {
        writeln!(stdout, "dry-run; pass --write to apply")
            .map_err(|err| format!("stdout: {err}"))?;
        return Ok(());
    }

    write_file_atomically(&path, doc.to_string().as_bytes())
        .map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(())
}

fn migrate_paths(
    write: bool,
    paths: &[PathBuf],
    explicit_config: Option<&Path>,
    stdout: &mut impl Write,
) -> Result<(), String> {
    let mut files = Vec::new();
    for item in discover_inputs(paths.to_vec()) {
        match item {
            DiscoveredItem::Path(path) => files.push((path, false)),
            DiscoveredItem::Error(path, err) => {
                return Err(format!("{}: {err}", path.display()));
            }
        }
    }
    for path in paths {
        if path.is_file() {
            if let Some((_, explicit)) = files.iter_mut().find(|(found, _)| found == path) {
                *explicit = true;
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("toml") {
                files.push((path.clone(), true));
            }
        }
    }

    let mut pending_writes = Vec::new();
    let mut conflicts = Vec::new();
    for (path, explicit) in files {
        if !explicit
            && file_is_ignored(Some(&path), explicit_config).map_err(|err| err.to_string())?
        {
            continue;
        }
        let original =
            fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        match rewrite_directives(&original) {
            Ok(None) => {}
            Ok(Some((rewritten, changes))) => {
                for change in &changes {
                    writeln!(stdout, "{}: {change}", path.display())
                        .map_err(|err| format!("stdout: {err}"))?;
                }
                pending_writes.push((path, rewritten));
            }
            Err(msg) => conflicts.push(format!("{}: {msg}", path.display())),
        }
    }

    if !conflicts.is_empty() {
        return Err(conflicts.join("\n"));
    }
    if pending_writes.is_empty() {
        writeln!(stdout, "no deprecated directive or mask names to migrate")
            .map_err(|err| format!("stdout: {err}"))?;
        return Ok(());
    }
    if !write {
        writeln!(stdout, "dry-run; pass --write to apply")
            .map_err(|err| format!("stdout: {err}"))?;
        return Ok(());
    }
    for (path, rewritten) in pending_writes {
        write_file_atomically(&path, rewritten.as_bytes())
            .map_err(|err| format!("{}: {err}", path.display()))?;
    }
    Ok(())
}

fn rewrite_directives(input: &str) -> Result<Option<(String, Vec<String>)>, String> {
    let mut found_old = Vec::new();
    let mut found_new = Vec::new();
    for line in input.lines() {
        let Some(body) = directive_body(line) else {
            continue;
        };
        for (old, new) in DIRECTIVE_RENAMES {
            if has_deprecated_name(body, old) {
                found_old.push((old, new));
            }
            if has_name(body, new) {
                found_new.push(new);
            }
        }
    }
    for (old, new) in &found_old {
        if found_new.contains(new) {
            return Err(format!("conflict: both {old} and {new} are set"));
        }
    }
    if found_old.is_empty() {
        return Ok(None);
    }

    let mut changes = Vec::new();
    let mut seen = Vec::new();
    for (old, new) in DIRECTIVE_RENAMES {
        if found_old.iter().any(|(name, _)| *name == old) && !seen.contains(&old) {
            seen.push(old);
            changes.push(format!("rewrite {old} -> {new}"));
        }
    }

    let mut out = String::with_capacity(input.len());
    for line in input.split_inclusive('\n') {
        if directive_body(line).is_some() {
            out.push_str(&rewrite_line(line));
        } else {
            out.push_str(line);
        }
    }
    if !input.ends_with('\n') && input.contains('\n') {
        // split_inclusive kept the last line without adding a newline.
    }
    Ok(Some((out, changes)))
}

fn directive_body(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let rest = trimmed.strip_prefix('#')?.trim_start();
    rest.strip_prefix("toml-fmt:")
}

fn has_deprecated_name(body: &str, name: &str) -> bool {
    if nested_sort_order_key(body, name) {
        return false;
    }
    has_name(body, name)
}

fn nested_sort_order_key(body: &str, name: &str) -> bool {
    if name != "table_keys_order" && name != "array_tables_order" {
        return false;
    }
    let Ok(doc) = body.trim().parse::<DocumentMut>() else {
        return false;
    };
    let Some(sort) = doc.get("sort") else {
        return false;
    };
    if let Some(table) = sort.as_table() {
        return table.contains_key(name);
    }
    sort.as_value()
        .and_then(Value::as_inline_table)
        .is_some_and(|table| table.contains_key(name))
}

fn has_name(body: &str, name: &str) -> bool {
    let mut rest = body;
    while let Some(idx) = rest.find(name) {
        let before = rest[..idx].chars().next_back();
        let after = rest[idx + name.len()..].chars().next();
        let boundary_before = before.is_none_or(|ch| !is_name_char(ch) && ch != '.');
        let boundary_after = after.is_none_or(|ch| !is_name_char(ch));
        if boundary_before && boundary_after {
            return true;
        }
        rest = &rest[idx + name.len()..];
    }
    false
}

fn is_name_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_' || ch == '-'
}

fn rewrite_line(line: &str) -> String {
    let mut out = line.to_owned();
    let body = directive_body(line).unwrap_or("");
    for (old, new) in DIRECTIVE_RENAMES {
        if nested_sort_order_key(body, old) {
            continue;
        }
        out = replace_name(&out, old, new);
    }
    out
}

fn replace_name(line: &str, old: &str, new: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(idx) = rest.find(old) {
        let before = rest[..idx].chars().next_back();
        let after = rest[idx + old.len()..].chars().next();
        let boundary_before = before.is_none_or(|ch| !is_name_char(ch) && ch != '.');
        let boundary_after = after.is_none_or(|ch| !is_name_char(ch));
        out.push_str(&rest[..idx]);
        if boundary_before && boundary_after {
            out.push_str(new);
        } else {
            out.push_str(old);
        }
        rest = &rest[idx + old.len()..];
    }
    out.push_str(rest);
    out
}

fn resolve_target(explicit: Option<&Path>, xdg: bool) -> Result<PathBuf, String> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }
    if xdg {
        let path = xdg_config_path().ok_or_else(|| "XDG config path is unavailable".to_owned())?;
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!("{}: no such config file", path.display()));
    }
    let cwd = std::env::current_dir().map_err(|err| format!("current directory: {err}"))?;
    find_project_config(&cwd.join("_.toml")).ok_or_else(|| {
        "no project config found (toml-fmt.toml or .config/toml-fmt.toml)".to_owned()
    })
}

fn migrate_document(doc: &mut DocumentMut, changes: &mut Vec<String>) -> Result<(), String> {
    let root = doc.as_table_mut();
    if root.contains_key("default") {
        let default = root
            .get_mut("default")
            .and_then(Item::as_table_mut)
            .ok_or_else(|| "default: expected a table".to_owned())?;
        migrate_table(default, "default", changes)?;
    } else {
        migrate_table(root, "", changes)?;
    }

    if let Some(overrides) = root.get_mut("override").and_then(Item::as_table_mut) {
        let patterns: Vec<String> = overrides.iter().map(|(key, _)| key.to_owned()).collect();
        for pattern in patterns {
            let table = overrides
                .get_mut(&pattern)
                .and_then(Item::as_table_mut)
                .ok_or_else(|| format!("override.\"{pattern}\": expected a table"))?;
            migrate_table(table, &format!("override.\"{pattern}\""), changes)?;
        }
    }
    Ok(())
}

fn migrate_table(table: &mut Table, prefix: &str, changes: &mut Vec<String>) -> Result<(), String> {
    let label = |key: &str| {
        if prefix.is_empty() {
            key.to_owned()
        } else {
            format!("{prefix}.{key}")
        }
    };

    for (flat, nested) in MOVES {
        let has_flat = table.contains_key(flat);
        let has_nested = table
            .get("sort")
            .and_then(Item::as_table)
            .is_some_and(|sort| sort.contains_key(nested));
        if has_flat && has_nested {
            return Err(format!(
                "conflict: both {} and {} are set",
                label(flat),
                label(&format!("sort.{nested}"))
            ));
        }
        if !has_flat {
            continue;
        }
        let item = table.remove(flat).expect("flat key present");
        let sort = table
            .entry("sort")
            .or_insert(Item::Table(Table::new()))
            .as_table_mut()
            .ok_or_else(|| format!("{}: expected a table", label("sort")))?;
        sort.insert(nested, item);
        changes.push(format!(
            "move {} -> {}",
            label(flat),
            label(&format!("sort.{nested}"))
        ));
    }
    Ok(())
}
