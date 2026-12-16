#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("no-comments-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        Self(root)
    }

    fn run(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_no-comments"))
            .arg(&self.0)
            .output()
            .unwrap()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn reports_comments_in_nested_rust_files_and_fails() {
    let tree = Tree::new(
        "dirty",
        &[
            ("a/b/one.rs", "// one\nfn f() {}\n"),
            ("two.rs", "fn g() {} /* two */\n"),
        ],
    );
    let out = tree.run();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(!out.status.success());
    assert!(stderr.contains("one.rs:1: comment: // one"), "{stderr}");
    assert!(stderr.contains("two.rs:1: comment: /* two */"), "{stderr}");
    assert!(
        stderr.lines().any(|l| l.starts_with("2 comment(s).")),
        "{stderr}"
    );
}

#[test]
fn skips_target_dirs_and_non_rust_files() {
    let tree = Tree::new(
        "clean",
        &[
            ("src/lib.rs", "fn f() {}\n"),
            ("target/debug/gen.rs", "// generated\n"),
            ("notes.md", "// not rust\n"),
        ],
    );
    let out = tree.run();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stderr.is_empty());
}
