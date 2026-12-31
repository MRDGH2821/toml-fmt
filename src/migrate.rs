use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Table};
use toml_fmt::config::{find_project_config, xdg_config_path};

use crate::atomic::write_file_atomically;

const MOVES: [(&str, &str); 5] = [
    ("sort_keys", "keys"),
    ("sort_tables", "tables"),
    ("sort_arrays", "arrays"),
    ("sort_inline_tables", "inline_tables"),
    ("sort_method", "method"),
];

pub fn run(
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
