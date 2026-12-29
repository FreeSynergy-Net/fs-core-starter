//! Group `more-`: one more module with ZERO change in the starter. The proof is by different examples; the rows add a second module
//! folder to a copy of the dev install and check that the starter's source tree is the same before and after and holds no example name.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash as _, Hasher as _};
use std::path::Path;

use fs_core_module::installed::Installed;

use crate::runner::install::{Install, module_with, scratch};
use crate::runner::rows::{Row, Verdict, green, not_wired, red};

/// Identifiers of the example programs and modules (never plain words that are also core concepts): none may appear in the starter's `src`.
const EXAMPLES: [&str; 8] = [
    "fs-clock",
    "fs-module-clock",
    "fs-tasks",
    "fs-module-tasks",
    "fs-writers",
    "fs-module-writers",
    "fs-demo",
    "fs-module-demo",
];

/// The rows of the group.
pub const ROWS: [Row; 3] = [
    Row {
        id: "more-add-folder",
        check: add_folder,
    },
    Row {
        id: "more-no-name-in-core",
        check: no_name_in_core,
    },
    Row {
        id: "more-same-path",
        check: |_| {
            not_wired(
                "module host called through the notation path: the starter cannot reach a started second module yet",
            )
        },
    },
];

fn src() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

/// Every `.rs` file under `folder` with its text, in path order.
fn sources(folder: &Path, into: &mut Vec<(String, String)>) {
    let mut entries: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            into.push((path.display().to_string(), text));
        }
    }
}

fn tree_hash() -> u64 {
    let mut files = Vec::new();
    sources(&src(), &mut files);
    let mut hasher = DefaultHasher::new();
    files.hash(&mut hasher);
    hasher.finish()
}

/// Copies the module folders of `from` (plain files only) into `to`.
fn copy_modules(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        if !path.join("module.toml").is_file() {
            continue;
        }
        let home = to.join(path.file_name().unwrap());
        std::fs::create_dir(&home).unwrap();
        for file in std::fs::read_dir(&path).unwrap() {
            let file = file.unwrap().path();
            std::fs::copy(&file, home.join(file.file_name().unwrap())).unwrap();
        }
    }
}

/// A second module folder is listed next to the first; the starter's source tree is identical before and after.
fn add_folder(install: &Install) -> Verdict {
    let before = tree_hash();
    let folder = scratch();
    copy_modules(&install.folder, folder.path());
    let mut host = match Installed::open(folder.path(), 0) {
        Ok(host) => host,
        Err(why) => return red(format!("the module host refused the folder: {why:?}")),
    };
    let first = host.list().count();
    module_with(folder.path(), "demo", "");
    if let Err(why) = host.refresh(1) {
        return red(format!(
            "the module host could not read the folder again: {why:?}"
        ));
    }
    let second = host.list().count();
    if tree_hash() != before {
        return red("the starter's source tree changed".to_owned());
    }
    if second == first + 1 && first >= 1 {
        green(&format!(
            "module host lists {first} then {second} modules after a new folder; starter src unchanged"
        ))
    } else {
        red(format!(
            "listed {first} then {second}, skipped {:?}",
            host.skipped()
        ))
    }
}

fn no_name_in_core(_: &Install) -> Verdict {
    let mut files = Vec::new();
    sources(&src(), &mut files);
    let hits: Vec<String> = files
        .iter()
        .flat_map(|(path, text)| {
            let lower = text.to_lowercase();
            EXAMPLES
                .iter()
                .filter(move |name| lower.contains(*name))
                .map(move |name| format!("{name} in {path}"))
        })
        .collect();
    if hits.is_empty() {
        green(&format!(
            "{} source files, no example module or program name",
            files.len()
        ))
    } else {
        red(format!("names in the starter: {hits:?}"))
    }
}
