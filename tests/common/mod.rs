#![allow(dead_code)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use toml_fmt::{
    ArrayOfTablesRule, ArraySortBy, CollapseConfig, Config, ExpandConfig, FileContext, SortConfig,
    format,
};

pub const BIN: &str = env!("CARGO_BIN_EXE_toml-fmt");

pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new(prefix: &str, name: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("{prefix}-{}-{}-{name}", std::process::id(), id));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn write(&self, rel: &str, content: &str) -> PathBuf {
        let path = self.0.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, content).unwrap();
        path
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn cmd_isolated(xdg: &Path) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.env("XDG_CONFIG_HOME", xdg);
    cmd.env("HOME", xdg);
    cmd
}

pub fn run_isolated(xdg: &Path, cwd: &Path, args: &[&str]) -> Output {
    cmd_isolated(xdg)
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

pub fn run_args<I, S>(args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let cwd = TempDir::new("toml-fmt-cmd", "cwd");
    let xdg = TempDir::new("toml-fmt-cmd", "xdg");
    cmd_isolated(xdg.path())
        .current_dir(cwd.path())
        .args(args)
        .output()
        .unwrap()
}

fn spawn_with_stdin(mut cmd: Command, input: &str) -> Output {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

pub fn run_stdin_isolated(xdg: &Path, cwd: &Path, args: &[&str], input: &str) -> Output {
    let mut cmd = cmd_isolated(xdg);
    cmd.current_dir(cwd).args(args);
    spawn_with_stdin(cmd, input)
}

pub fn run_with_stdin(args: &[&str], input: &str) -> Output {
    let cwd = TempDir::new("toml-fmt-stdin", "cwd");
    let xdg = TempDir::new("toml-fmt-stdin", "xdg");
    let mut cmd = cmd_isolated(xdg.path());
    cmd.current_dir(cwd.path()).args(args);
    spawn_with_stdin(cmd, input)
}

pub fn fmt_with(input: &str, config: &Config) -> String {
    let out = format(input, config, &FileContext::default()).unwrap();
    let again = format(&out, config, &FileContext::default()).unwrap();
    assert_eq!(out, again, "formatting is not idempotent for:\n{input:?}");
    out
}

pub fn depth_cfg(depth: usize) -> Config {
    Config {
        expand: ExpandConfig {
            table_depth: Some(depth),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(depth),
            ..CollapseConfig::default()
        },
        ..Config::default()
    }
}

pub fn aot_name_sort_config() -> Config {
    Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                path: "$.items".to_owned(),
                by: ArraySortBy::Key("name".to_owned()),
                ..ArrayOfTablesRule::default()
            }],
        },
        ..Config::default()
    }
}

pub fn assert_err_exit(out: &Output, code: i32, contains: Option<&str>) {
    assert_eq!(
        out.status.code(),
        Some(code),
        "stderr: {:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stdout.is_empty(),
        "expected empty stdout, got: {:?}",
        String::from_utf8_lossy(&out.stdout)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("toml-fmt:"),
        "expected toml-fmt: prefix, got: {stderr:?}"
    );
    if let Some(needle) = contains {
        assert!(
            stderr.contains(needle),
            "expected {needle:?} in stderr, got: {stderr:?}"
        );
    }
}

pub fn assert_ok_stdout(out: &Output, expected: &str) {
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
}

pub fn assert_clean_ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
}
