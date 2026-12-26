//! Group `platform-`: the same part asked on fedora, windows and web, plus an apple compile-only row. OS behaviour lives as parts on
//! the OS node objects (os, unix, linux, fedora, windows, web, apple), never as `if`/`else` or `cfg` branches in core code. Most rows
//! are red and name the part that is not wired; no row is faked. Two rows are real: a scan of the core crates' source for OS branches
//! (`cfg_scan.rs`) and a row that plants every spelling of such a branch to prove the scan does not lie green.
//!
//! Which rows could turn green only through a `cfg` branch in core code: none is accepted; such a row stays red and the table says so.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::cfg_scan;
use crate::install::{Install, scratch};
use crate::rows::{Row, Verdict, not_wired, red};

/// The rows of the group.
pub const ROWS: [Row; 9] = [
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
    Row {
        id: "platform-cfg-scan-catches-plants",
        check: scan_catches_plants,
    },
];

/// No OS branch in the source of the core crates (every `fs-core-*` crate except the OS crate and its nodes) of every core repo. The
/// repos come from `FS_CASES_CORE_REPOS`, a list of checkout folders separated by `:`; without it the row is red and says so (a default
/// path could be a stale checkout).
fn no_cfg_in_core(_: &Install) -> Verdict {
    let Some(list) = std::env::var_os("FS_CASES_CORE_REPOS") else {
        return not_wired(
            "set FS_CASES_CORE_REPOS to the checkout folders of the core repos, separated by `:`; the scan has no default path",
        );
    };
    let mut hits = Vec::new();
    for repo in std::env::split_paths(&list) {
        let Some(found) = cfg_scan::scan(&repo) else {
            return not_wired(&format!(
                "no core crate found to scan in {}",
                repo.display()
            ));
        };
        hits.extend(found);
    }
    if hits.is_empty() {
        return Verdict::Green(
            "no cfg, cfg! or cfg_attr naming unix, windows, target_os, target_family or target_vendor and no std::os in the source of the core crates of the listed repos".to_owned(),
        );
    }
    let shown = hits.iter().take(20).cloned().collect::<Vec<_>>().join("; ");
    Verdict::Red(format!(
        "{} cfg-only: OS branches in core code: {shown}",
        hits.len()
    ))
}

/// The scan must not lie green: planted branches in every spelling are found, an exempt node crate and a clean crate are not.
fn scan_catches_plants(_: &Install) -> Verdict {
    let folder = scratch();
    let write = |name: &str, text: &str| {
        let src = folder.path().join("crates").join(name).join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("lib.rs"), text).unwrap();
    };
    let plants = [
        "#[cfg(any(unix, test))]\nfn a() {}",
        "fn b() { if cfg!(windows) {} }",
        "#[cfg_attr(unix, derive(Debug))]\nstruct C;",
        "#[cfg(not(target_family = \"windows\"))]\nfn d() {}",
        "use std::os::fd::RawFd;",
        "#[cfg(all(test,\n    target_vendor = \"apple\"))]\nfn e() {}",
    ];
    write("fs-core-plant", &plants.join("\n"));
    write(
        "fs-core-clean",
        "#[cfg(test)]\nmod tests {}\n// cfg(unix) in a comment\n",
    );
    write("fs-core-os-linux", "#[cfg(unix)]\nfn node() {}");
    write("fs-core-os", "#[cfg(windows)]\nfn os() {}");
    let Some(hits) = cfg_scan::scan(folder.path()) else {
        return red("the scan found no crate in the planted folder".to_owned());
    };
    let in_plant = hits
        .iter()
        .filter(|hit| hit.contains("fs-core-plant"))
        .count();
    let elsewhere = hits
        .iter()
        .filter(|hit| !hit.contains("fs-core-plant"))
        .count();
    if in_plant == plants.len() && elsewhere == 0 {
        return Verdict::Green(format!(
            "the scan finds all {in_plant} planted spellings (any, cfg!, cfg_attr, not, target_family, std::os, a multi-line cfg) and none in a clean crate, a comment, a feature named like a system, the OS crate or a node crate"
        ));
    }
    red(format!(
        "planted {} spellings, found {in_plant}; {elsewhere} hits where none belong: {hits:?}",
        plants.len()
    ))
}
