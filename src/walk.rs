use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub enum DiscoveredItem {
    Path(PathBuf),
    Error(PathBuf, io::Error),
}

pub fn discover_inputs(args: Vec<PathBuf>) -> Vec<DiscoveredItem> {
    let mut items = Vec::new();
    for arg in args {
        if arg.as_os_str() == "-" {
            items.push(DiscoveredItem::Path(arg));
            continue;
        }
        match fs::metadata(&arg) {
            Ok(meta) if meta.is_dir() => walk_dir(&arg, &mut items),
            Ok(_) => items.push(DiscoveredItem::Path(arg)),
            Err(err) => items.push(DiscoveredItem::Error(arg, err)),
        }
    }
    items
}

fn walk_dir(dir: &Path, items: &mut Vec<DiscoveredItem>) {
    let read_dir = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(err) => {
            items.push(DiscoveredItem::Error(dir.to_path_buf(), err));
            return;
        }
    };

    let mut entries = Vec::new();
    for entry in read_dir {
        match entry {
            Ok(entry) => entries.push(entry),
            Err(err) => items.push(DiscoveredItem::Error(dir.to_path_buf(), err)),
        }
    }
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(err) => {
                items.push(DiscoveredItem::Error(path, err));
                continue;
            }
        };

        if file_type.is_dir() {
            if entry.file_name() == ".git" {
                continue;
            }
            walk_dir(&path, items);
        } else if (file_type.is_file() || (file_type.is_symlink() && path.is_file()))
            && path.extension().and_then(|ext| ext.to_str()) == Some("toml")
        {
            items.push(DiscoveredItem::Path(path));
        }
    }
}
