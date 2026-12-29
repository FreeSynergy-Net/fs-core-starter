//! The scan for operating system branches in core code: no `cfg(..)`, `cfg!(..)` or `cfg_attr(..)` that names `unix`, `windows`,
//! `target_os`, `target_family` or `target_vendor` anywhere inside it (so `cfg(any(unix, ..))`, `cfg(not(windows))` and `cfg!(unix)` are
//! found too), no `std::os`, and no runtime branch on `std::env::consts::OS` or `FAMILY`, in the `src` and the `build.rs` of every
//! `fs-core-*` crate except the OS crate and its node crates; no `build.rs` reading `CARGO_CFG_TARGET_*`; and in their `Cargo.toml` no
//! `[target.*]` table at all and no dependency on a system crate, also under another name (`package = "libc"`) (`libc`, `nix`, `rustix`, `windows`, `windows-sys`). The
//! exempt names and the word lists are data. Known limits: a raw string or a `'"'` character literal inside a `cfg(..)` is not handled.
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
/// Text patterns in source that are an OS branch by themselves.
const SOURCE_PATTERNS: [&str; 5] = [
    "std::os",
    "env::consts",
    "CARGO_CFG_TARGET_OS",
    "CARGO_CFG_TARGET_FAMILY",
    "CARGO_CFG_UNIX",
];
/// Crates a core crate must not depend on (they are the OS crate's business).
const SYSTEM_CRATES: [&str; 6] = [
    "libc",
    "nix",
    "rustix",
    "windows",
    "windows-sys",
    "windows_sys",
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

/// The text with the inside of every string literal blanked (same length, newlines kept), so `feature = "unix-socket"` and a text like
/// `"cfg(unix)"` do not read as an OS branch.
fn without_strings(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut escaped = false;
    for c in text.chars() {
        if !in_string {
            in_string = c == '"';
            out.push(c);
        } else if escaped {
            escaped = false;
            out.push(if c == '\n' { '\n' } else { ' ' });
        } else if c == '\\' {
            escaped = true;
            out.push(' ');
        } else if c == '"' {
            in_string = false;
            out.push(c);
        } else {
            out.push(if c == '\n' { '\n' } else { ' ' });
        }
    }
    out
}

fn names_a_system(inner: &str) -> Option<&'static str> {
    first_system_word(&without_strings(inner))
}

/// The first of the system words in the text, looked for as whole words.
fn first_system_word(text: &str) -> Option<&'static str> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .find_map(|word| WORDS.iter().copied().find(|known| *known == word))
}

/// The text with every comment (`//` to the end of the line, `/* .. */`, nested) blanked and every character kept as a space or a newline,
/// so offsets and line numbers stay the same. A `//` inside a string literal is not a comment.
fn without_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    let mut in_string = false;
    let mut block_depth = 0usize;
    while at < chars.len() {
        let c = chars[at];
        let next = chars.get(at + 1).copied();
        if block_depth > 0 {
            if c == '/' && next == Some('*') {
                block_depth += 1;
                out.push_str("  ");
                at += 2;
            } else if c == '*' && next == Some('/') {
                block_depth -= 1;
                out.push_str("  ");
                at += 2;
            } else {
                out.push(if c == '\n' { '\n' } else { ' ' });
                at += 1;
            }
        } else if in_string {
            out.push(c);
            if c == '\\' {
                if let Some(escaped) = next {
                    out.push(escaped);
                    at += 1;
                }
            } else if c == '"' {
                in_string = false;
            }
            at += 1;
        } else if c == '/' && next == Some('/') {
            while at < chars.len() && chars[at] != '\n' {
                out.push(' ');
                at += 1;
            }
        } else if c == '/' && next == Some('*') {
            block_depth = 1;
            out.push_str("  ");
            at += 2;
        } else {
            if c == '"' {
                in_string = true;
            }
            out.push(c);
            at += 1;
        }
    }
    out
}

fn hits_of(text: &str, shown: &str) -> Vec<String> {
    let code = without_comments(text);
    let bare = without_strings(&code);
    let line_of = |at: usize| code[..at].bytes().filter(|b| *b == b'\n').count() + 1;
    let mut hits = Vec::new();
    for head in HEADS {
        for (at, _) in bare.match_indices(head) {
            let before = bare[..at].chars().next_back();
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
    for pattern in SOURCE_PATTERNS {
        for (at, _) in code.match_indices(pattern) {
            hits.push(format!("{shown}:{} `{pattern}`", line_of(at)));
        }
    }
    hits
}

/// The OS branches of one `Cargo.toml`: a `[target.'cfg(..)']` table that names a system, and a dependency on a system crate.
fn manifest_hits(text: &str, shown: &str) -> Vec<String> {
    let mut hits = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let at = number + 1;
        if line.starts_with("[target.") {
            hits.push(format!(
                "{shown}:{at} a target table (any target is an OS branch)"
            ));
        }
        let key = line
            .split(['=', ' ', '.'])
            .next()
            .unwrap_or("")
            .trim_matches('"');
        let renamed = line
            .split("package")
            .nth(1)
            .and_then(|rest| rest.split('"').nth(1));
        let is_table = line.starts_with('[')
            && SYSTEM_CRATES
                .iter()
                .any(|name| line.ends_with(&format!(".{name}]")));
        if SYSTEM_CRATES.contains(&key)
            || is_table
            || renamed.is_some_and(|name| SYSTEM_CRATES.contains(&name))
        {
            hits.push(format!("{shown}:{at} a dependency on a system crate"));
        }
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
        let build_script = folder.join("build.rs");
        if build_script.is_file() {
            files.push(build_script);
        }
        let manifest = folder.join("Cargo.toml");
        if let Ok(text) = std::fs::read_to_string(&manifest) {
            let shown = manifest
                .strip_prefix(repo)
                .unwrap_or(&manifest)
                .display()
                .to_string();
            hits.extend(manifest_hits(&text, &shown));
        }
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
