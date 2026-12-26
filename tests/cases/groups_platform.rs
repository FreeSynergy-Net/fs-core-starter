//! Group `platform-`: the same part asked on fedora, windows and web, plus an apple compile-only row. OS behaviour lives as parts on
//! the OS node objects (os, unix, linux, fedora, windows, web, apple), never as `if`/`else` or `cfg` branches in core code. Seven rows
//! are red and name the part that is not wired; no row is faked. The last row is a real scan of the core crates' source.
//!
//! Which rows could turn green only through a `cfg` branch in core code: none is accepted; such a row stays red and the table says so.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use std::path::{Path, PathBuf};

use crate::install::Install;
use crate::rows::{Row, Verdict, not_wired};

/// The core crates that must not branch on the operating system (the OS crate and the node crates may).
const CORE_CRATES: [&str; 1] = ["fs-core-connector"];
const CORE_PREFIXES: [&str; 1] = ["fs-core-door-"];
/// Text that names an operating system branch in code.
const BRANCHES: [&str; 5] = [
    "cfg(unix",
    "cfg(windows",
    "cfg(not(unix",
    "target_os",
    "std::os",
];

/// The rows of the group.
pub const ROWS: [Row; 8] = [
    Row {
        id: "platform-peer-fedora",
        check: |_| {
            not_wired(
                "`peer` asked on a fedora host over a real local link returns uid, gid and pid of the caller, read once (node linux, child fedora)",
            )
        },
    },
    Row {
        id: "platform-peer-windows",
        check: |_| {
            not_wired(
                "`peer` on windows returns the token user of the pipe client, or Away with a reason, never the linux answer (node windows)",
            )
        },
    },
    Row {
        id: "platform-peer-web",
        check: |_| not_wired("`peer` on web is Away with reason `no-local-peer` (node web)"),
    },
    Row {
        id: "platform-privilege-fedora",
        check: |_| {
            not_wired(
                "`privilege` for one command on fedora shows the auth_admin check and builds `pkexec <program> <args>`, no cache, never run in the case (node linux/fedora)",
            )
        },
    },
    Row {
        id: "platform-privilege-web",
        check: |_| not_wired("`privilege` on web is Away with reason `no-elevation` (node web)"),
    },
    Row {
        id: "platform-clock-boot-web",
        check: |_| {
            not_wired(
                "`boot_clock` on web is Away with reason `no-suspend-count`, never reduced and never a wall-clock value (node web)",
            )
        },
    },
    Row {
        id: "platform-apple-compile",
        check: |_| {
            not_wired(
                "compile-only: the apple and unix-family crates and the neutral list build with `cargo check --locked` for aarch64-apple-darwin, x86_64-apple-darwin and aarch64-apple-ios with no signing key; green reads \"compiled, unsigned\" from the CI fact, runs no binary (node apple)",
            )
        },
    },
    Row {
        id: "platform-no-cfg-in-core",
        check: no_cfg_in_core,
    },
];

/// The `src` folders of the core crates in a repo (a workspace of crates, or one crate).
fn core_sources(repo: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(repo.join("crates")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            CORE_CRATES.contains(&name.as_str())
                || CORE_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
        })
        .map(|entry| entry.path().join("src"))
        .collect()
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

/// No `cfg(unix|windows|target_os)` and no `std::os` in the core crates. The repo comes from `FS_CASES_CONNECTOR_REPO`, else the
/// connector checkout next to the starter.
fn no_cfg_in_core(_: &Install) -> Verdict {
    let repo = std::env::var_os("FS_CASES_CONNECTOR_REPO").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../connector-0cb7b16"),
        PathBuf::from,
    );
    let mut files = Vec::new();
    let folders = core_sources(&repo);
    if folders.is_empty() {
        return not_wired(
            "no core crate found to scan (set FS_CASES_CONNECTOR_REPO to the connector repo)",
        );
    }
    for folder in folders {
        rust_files(&folder, &mut files);
    }
    let mut hits = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for (number, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for branch in BRANCHES {
                if line.contains(branch) {
                    let shown = file.strip_prefix(&repo).unwrap_or(&file).display();
                    hits.push(format!("{shown}:{} `{branch}`", number + 1));
                }
            }
        }
    }
    if hits.is_empty() {
        return Verdict::Green(
            "no cfg(unix|windows|target_os) and no std::os in the source of the core crates"
                .to_owned(),
        );
    }
    let shown = hits.iter().take(20).cloned().collect::<Vec<_>>().join("; ");
    Verdict::Red(format!(
        "{} cfg-only: OS branches in core code: {shown}",
        hits.len()
    ))
}
