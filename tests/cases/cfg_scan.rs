//! The scan for operating system branches in core code: no `cfg(..)`, `cfg!(..)` or `cfg_attr(..)` that names `unix`, `windows`,
//! `target_os`, `target_family` or `target_vendor` anywhere inside it (so `cfg(any(unix, ..))`, `cfg(not(windows))` and `cfg!(unix)` are
//! found too), and no `std::os`, in the `src` of every `fs-core-*` crate except the OS crate and its node crates. The exempt names are data.
//!
//! Pattern: Architecture test - reads the source files, never builds anything.

use std::path::{Path, PathBuf};

/// The crates that may hold OS behaviour: the OS crate and the node crates named after it.
const EXEMPT_NAME: &str = "fs-core-os";
const EXEMPT_PREFIX: &str = "fs-core-os-";
/// The words that name an operating system branch inside a `cfg`.
const WORDS: [&str; 5] = [
    "unix",
    "windows",
    "target_os",
    "target_family",
    "target_vendor",
];
/// The attribute and macro heads that are read.
const HEADS: [&str; 3] = ["cfg_attr(", "cfg!(", "cfg("];

fn is_core_crate(name: &str) -> bool {
    name.starts_with("fs-core-") && name != EXEMPT_NAME && !name.starts_with(EXEMPT_PREFIX)
}

fn rust_files(folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The text inside the parentheses that open at `open` (the index of the `(`), balanced, or the rest of the text.
fn inside(text: &str, open: usize) -> &str {
    let mut depth = 0usize;
    for (offset, byte) in text.as_bytes()[open..].iter().enumerate() {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return &text[open + 1..open + offset];
                }
            }
            _ => {}
        }
    }
    &text[open + 1..]
}

/// The text with the inside of every string literal removed, so `feature = "unix-socket"` does not read as an OS branch.
fn without_strings(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut escaped = false;
    for c in text.chars() {
        match (in_string, c) {
            (true, _) if escaped => escaped = false,
            (true, '\\') => escaped = true,
            (true, '"') => {
                in_string = false;
                out.push(' ');
            }
            (true, _) => {}
            (false, '"') => {
                in_string = true;
                out.push(' ');
            }
            (false, _) => out.push(c),
        }
    }
    out
}

fn names_a_system(inner: &str) -> Option<&'static str> {
    without_strings(inner)
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .find_map(|word| WORDS.iter().copied().find(|known| *known == word))
}

/// The text without comment lines, with every character of a comment line blanked so offsets and line numbers stay the same.
fn without_comments(text: &str) -> String {
    text.split_inclusive('\n')
        .map(|line| {
            if line.trim_start().starts_with("//") {
                line.chars()
                    .map(|c| if c == '\n' { c } else { ' ' })
                    .collect()
            } else {
                line.to_owned()
            }
        })
        .collect()
}

fn hits_of(text: &str, shown: &str) -> Vec<String> {
    let code = without_comments(text);
    let line_of = |at: usize| code[..at].bytes().filter(|b| *b == b'\n').count() + 1;
    let mut hits = Vec::new();
    for head in HEADS {
        for (at, _) in code.match_indices(head) {
            let before = code[..at].chars().next_back();
            let word_start = !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
            if !word_start {
                continue;
            }
            if let Some(word) = names_a_system(inside(&code, at + head.len() - 1)) {
                hits.push(format!(
                    "{shown}:{} `{}..` names `{word}`",
                    line_of(at),
                    head.trim_end_matches('(')
                ));
            }
        }
    }
    for (at, _) in code.match_indices("std::os") {
        hits.push(format!("{shown}:{} `std::os`", line_of(at)));
    }
    hits
}

/// All OS branches in the `src` of the core crates of `repo` (a workspace with a `crates` folder). `None` when no core crate is found.
pub fn scan(repo: &Path) -> Option<Vec<String>> {
    let entries = std::fs::read_dir(repo.join("crates")).ok()?;
    let mut crates: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| is_core_crate(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .collect();
    if crates.is_empty() {
        return None;
    }
    crates.sort();
    let mut hits = Vec::new();
    for folder in crates {
        let mut files = Vec::new();
        rust_files(&folder.join("src"), &mut files);
        files.sort();
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            let shown = file
                .strip_prefix(repo)
                .unwrap_or(&file)
                .display()
                .to_string();
            hits.extend(hits_of(&text, &shown));
        }
    }
    Some(hits)
}
