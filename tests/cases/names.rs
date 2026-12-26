//! The names scan: no program or module name in the code of the new repos.
//!
//! It flags (a) a string literal that is exactly a program name, (b) a string literal or identifier that holds a module crate name
//! (`fs-module-` or `fs_module_`; the module host's own `fs-core-module` is not one), and (c) the module names `planning` and `task` as a
//! whole string literal outside test code. Comments, generated `*_capnp.rs` files, test files (`tests.rs`, `*_tests.rs`) and everything
//! after a `#[cfg(test)]` line are skipped. It cannot prove that a crate's behaviour does not depend on a program: it finds names, not
//! dependencies.
//!
//! Pattern: Architecture test - reads the source files, never builds anything.

use std::path::{Path, PathBuf};

use crate::runner::rows::Verdict;

const PROGRAMS: [&str; 6] = [
    "tasks",
    "writers",
    "calendars",
    "fs-tasks",
    "fs-writers",
    "fs-calendars",
];
const MODULES: [&str; 2] = ["planning", "task"];
const MODULE_CRATES: [&str; 2] = ["fs-module-", "fs_module_"];

const REPOS: [&str; 4] = [
    "fc-formats/crates",
    "fc-module-push",
    "fc-core-starter",
    "connector-0cb7b16/crates",
];

fn is_test_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == "tests.rs" || name.ends_with("_tests.rs"))
}

fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs")
            && !path.to_string_lossy().ends_with("_capnp.rs")
            && !is_test_file(&path)
        {
            out.push(path);
        }
    }
}

/// The `src` folders of a repo or of the crates of a workspace.
fn src_folders(repo: &Path) -> Vec<PathBuf> {
    let own = repo.join("src");
    if own.is_dir() {
        return vec![own];
    }
    std::fs::read_dir(repo)
        .map(|entries| entries.flatten().map(|e| e.path().join("src")).collect())
        .unwrap_or_default()
}

/// The string literals of one line of code (the text between the quotes, escapes kept as written).
fn literals(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current: Option<String> = None;
    let mut escaped = false;
    for c in line.chars() {
        match (&mut current, c) {
            (Some(_), _) if escaped => {
                escaped = false;
                current.as_mut().unwrap().push(c);
            }
            (Some(_), '\\') => escaped = true,
            (Some(text), '"') => {
                found.push(std::mem::take(text));
                current = None;
            }
            (Some(text), _) => text.push(c),
            (None, '"') => current = Some(String::new()),
            (None, _) => {}
        }
    }
    found
}

fn hits_of(line: &str) -> Vec<String> {
    let mut hits = Vec::new();
    for text in literals(line) {
        if PROGRAMS.contains(&text.as_str()) || MODULES.contains(&text.as_str()) {
            hits.push(format!("literal \"{text}\""));
        }
    }
    for crate_name in MODULE_CRATES {
        if line.contains(crate_name) {
            hits.push(format!("`{crate_name}`"));
        }
    }
    hits
}

pub fn no_names() -> Verdict {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut hits = Vec::new();
    for repo in REPOS {
        let mut files = Vec::new();
        for folder in src_folders(&base.join(repo)) {
            sources(&folder, &mut files);
        }
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            for (number, line) in text.lines().enumerate() {
                if line.contains("#[cfg(test)]") {
                    break;
                }
                if line.trim_start().starts_with("//") {
                    continue;
                }
                for hit in hits_of(line) {
                    let shown = file.strip_prefix(&base).unwrap_or(&file).display();
                    hits.push(format!("{shown}:{} {hit}", number + 1));
                }
            }
        }
    }
    if hits.is_empty() {
        return Verdict::Green(
            "no program name literal, no module crate name and no `planning`/`task` literal in the code of src of fc-formats, fc-module-push, fc-core-starter and the connector crates; it finds names, it cannot prove a crate's behaviour does not depend on a program".to_owned(),
        );
    }
    let shown = hits.iter().take(40).cloned().collect::<Vec<_>>().join("; ");
    Verdict::Red(format!("{} hits: {shown}", hits.len()))
}
