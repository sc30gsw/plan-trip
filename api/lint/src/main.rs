use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs, io};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            if path.file_name().is_none_or(|n| n != "target") {
                rust_files(&path, out)?;
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn main() -> io::Result<ExitCode> {
    let mut files = Vec::new();
    for root in env::args().skip(1) {
        rust_files(Path::new(&root), &mut files)?;
    }
    files.sort();
    let mut found: usize = 0;
    for file in &files {
        for comment in plan_trip_lint::comments(&fs::read_to_string(file)?) {
            eprintln!(
                "{}:{}: comment: {}",
                file.display(),
                comment.line,
                comment.text.lines().next().unwrap_or_default()
            );
            found += 1;
        }
    }
    if found == 0 {
        Ok(ExitCode::SUCCESS)
    } else {
        eprintln!(
            "{found} comment(s). Say it in names and types, or in docs/spec.md and .ael/system.k."
        );
        Ok(ExitCode::FAILURE)
    }
}
