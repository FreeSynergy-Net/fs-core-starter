//! The two scan rows of the platform group: no OS branch in the source of the core crates, and a plant row that proves the scan does not lie green.
//!
//! Pattern: Table of rows - one function per row.

use crate::runner::cfg_scan;
use crate::runner::install::{Install, scratch};
use crate::runner::rows::{Verdict, not_wired, red};

/// No OS branch in the source of the core crates (every `fs-core-*` crate except the OS crate and its nodes) of every core repo. The
/// repos come from `FS_CASES_CORE_REPOS`, a list of checkout folders separated by `:`; without it the row is red and says so (a default
/// path could be a stale checkout).
pub fn no_cfg_in_core(_: &Install) -> Verdict {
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

/// The scan must not lie green: planted branches in every spelling are found, and an exempt node crate, a clean crate, a comment of
/// every kind and a feature named like a system are not.
pub fn scan_catches_plants(_: &Install) -> Verdict {
    let folder = scratch();
    let write = |name: &str, file: &str, text: &str| {
        let path = folder.path().join("crates").join(name).join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let plants = [
        "#[cfg(any(unix, test))]\nfn a() {}",
        "fn b() { if cfg!(windows) {} }",
        "#[cfg_attr(unix, derive(Debug))]\nstruct C;",
        "#[cfg(not(target_family = \"windows\"))]\nfn d() {}",
        "use std::os::fd::RawFd;",
        "#[cfg(all(test,\n    target_vendor = \"apple\"))]\nfn e() {}",
    ];
    write("fs-core-plant", "src/lib.rs", &plants.join("\n"));
    write(
        "fs-core-plant-runtime",
        "src/lib.rs",
        "fn f() -> bool { std::env::consts::OS == \"linux\" }",
    );
    write(
        "fs-core-plant-family",
        "src/lib.rs",
        "fn f() -> bool { std::env::consts::FAMILY == \"unix\" }",
    );
    write(
        "fs-core-plant-manifest",
        "Cargo.toml",
        "[package]\nname = \"x\"\n[target.'cfg(unix)'.dependencies]\nserde = \"1\"\n",
    );
    write(
        "fs-core-plant-crate",
        "Cargo.toml",
        "[package]\nname = \"x\"\n[dependencies]\nlibc = \"0.2\"\n",
    );
    write(
        "fs-core-plant-build",
        "build.rs",
        "fn main() { let _ = std::env::var(\"CARGO_CFG_TARGET_OS\"); }",
    );
    write(
        "fs-core-clean",
        "src/lib.rs",
        "#[cfg(test)]\nmod tests {}\n// cfg(unix) in a comment\nfn g() {} // trailing cfg!(windows)\n/* cfg(unix) in a block /* nested */ */\n#[cfg(feature = \"unix-socket\")]\nfn f() { let _ = \"// not a comment cfg(unix)\"; }\n",
    );
    write(
        "fs-core-clean",
        "Cargo.toml",
        "[package]\nname = \"x\"\n[dependencies]\nserde = \"1\"\n",
    );
    write(
        "fs-core-os-linux",
        "src/lib.rs",
        "#[cfg(unix)]\nfn node() {}",
    );
    write("fs-core-os", "src/lib.rs", "#[cfg(windows)]\nfn os() {}");
    write(
        "fs-core-os",
        "Cargo.toml",
        "[dependencies]\nlibc = \"0.2\"\n",
    );
    let Some(hits) = cfg_scan::scan(folder.path()) else {
        return red("the scan found no crate in the planted folder".to_owned());
    };
    let found = |name: &str| {
        hits.iter()
            .filter(|hit| hit.contains(&format!("/{name}/")))
            .count()
    };
    let in_plant = found("fs-core-plant");
    let single = [
        "fs-core-plant-runtime",
        "fs-core-plant-family",
        "fs-core-plant-manifest",
        "fs-core-plant-crate",
        "fs-core-plant-build",
    ];
    let missed: Vec<&str> = single
        .iter()
        .copied()
        .filter(|name| found(name) == 0)
        .collect();
    let elsewhere = hits
        .iter()
        .filter(|hit| !hit.contains("/fs-core-plant"))
        .count();
    if in_plant == plants.len() && missed.is_empty() && elsewhere == 0 {
        return Verdict::Green(format!(
            "the scan finds all {in_plant} planted cfg spellings (any, cfg!, cfg_attr, not, target_family, std::os, a multi-line cfg), a runtime branch on consts::OS and consts::FAMILY, a target table (also a target triple), a system crate (also a renamed one) in a manifest, a `use` of env::consts and a build script reading CARGO_CFG_TARGET_OS, and nothing in a clean crate, any kind of comment, a feature named like a system, a string with slashes, the OS crate or a node crate"
        ));
    }
    red(format!(
        "planted {} spellings, found {in_plant}; missed crates {missed:?}; {elsewhere} hits where none belong: {hits:?}",
        plants.len()
    ))
}
