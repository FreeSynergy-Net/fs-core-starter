//! The names scan: no program or module name in the code of the new repos.
//!
//! Pattern: Architecture test - reads the source files, never builds anything. A name is a whole word (letters, digits and `_` around it
//! end the word) on a line of code; comment lines and the generated schema files (`*_capnp.rs`) are not code of ours.

use std::path::{Path, PathBuf};

use crate::rows::Verdict;

const NAMES: [&str; 8] = [
    "tasks", "writers", "planning", "task", "document", "person", "event", "workflow",
];

const REPOS: [&str; 4] = [
    "fc-formats/crates",
    "fc-module-push",
    "fc-core-starter",
    "connector-0cb7b16/crates",
];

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

fn has_word(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + word.len()..].chars().next();
        let inside = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        !inside(before) && !inside(after)
    })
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
                if line.trim_start().starts_with("//") {
                    continue;
                }
                for name in NAMES.iter().filter(|name| has_word(line, name)) {
                    let shown = file.strip_prefix(&base).unwrap_or(&file).display();
                    hits.push(format!("{shown}:{} `{name}`", number + 1));
                }
            }
        }
    }
    if hits.is_empty() {
        return Verdict::Green("no program or module name in the code of src".to_owned());
    }
    let shown = hits.iter().take(40).cloned().collect::<Vec<_>>().join("; ");
    Verdict::Red(format!("{} hits: {shown}", hits.len()))
}
