//! Group `platform-`: the same part asked on fedora, windows and web, plus an apple compile-only row. OS behaviour lives as parts on
//! the OS node objects (os, unix, linux, fedora, windows, web, apple), never as `if`/`else` or `cfg` branches in core code. Most rows
//! are red and name the part that is not wired; no row is faked. Two rows are real: a scan of the core crates' source for OS branches
//! (`cfg_scan.rs`) and a row that plants every spelling of such a branch to prove the scan does not lie green.
//!
//! Which rows could turn green only through a `cfg` branch in core code: none is accepted; such a row stays red and the table says so.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::runner::cfg_scan;
use crate::runner::install::{Install, scratch};
use crate::runner::rows::{Row, Verdict, green, not_wired, red};
use fs_core_os::{ElevatedCommand, OsNode as _, PlanId, Refusal, WebNode, WindowsNode, this_node};
use std::os::fd::AsFd as _;
use std::path::Path;

/// The install helper the privilege part asks for (the packaged path of the fedora build).
const INSTALL_HELPER: &str = "/usr/bin/fs-install-helper";

/// The code of a refusal, or `answered`: the rows name the code, never a sentence.
fn code<T>(answer: Result<T, Refusal>) -> &'static str {
    answer.err().map_or("answered", Refusal::code)
}

fn expect_code<T>(what: &str, answer: Result<T, Refusal>, wanted: &str) -> Verdict {
    let got = code(answer);
    if got == wanted {
        green(&format!("{what} answers `{wanted}`"))
    } else {
        red(format!("{what} answered `{got}`, not `{wanted}`"))
    }
}

fn peer_fedora(_: &Install) -> Verdict {
    let Ok((one, _two)) = std::os::unix::net::UnixStream::pair() else {
        return red("no local socket pair".to_owned());
    };
    match this_node().peer().peer_of(one.as_fd()) {
        Ok(facts) if i64::from(facts.pid) == i64::from(std::process::id()) => {
            green("the linux node reads uid, pid and start of the caller over a real local link")
        }
        Ok(_) => red("the peer facts name another process than the caller of the pair".to_owned()),
        Err(refusal) => red(format!(
            "the linux node refused the peer of a local link: `{}`",
            refusal.code()
        )),
    }
}

fn peer_windows(_: &Install) -> Verdict {
    let Ok((one, _two)) = std::os::unix::net::UnixStream::pair() else {
        return red("no local socket pair".to_owned());
    };
    expect_code(
        "`peer` on windows",
        WindowsNode.peer().peer_of(one.as_fd()),
        "not-answered",
    )
}

fn peer_web(_: &Install) -> Verdict {
    let Ok((one, _two)) = std::os::unix::net::UnixStream::pair() else {
        return red("no local socket pair".to_owned());
    };
    expect_code(
        "`peer` on web",
        WebNode.peer().peer_of(one.as_fd()),
        "no-local-peer",
    )
}

fn privilege_fedora(_: &Install) -> Verdict {
    let node = this_node();
    if node.privilege().can_ask().is_err() {
        return red("the linux node says it cannot ask for elevation".to_owned());
    }
    let helper = match node.trusted_program().trust_tool(Path::new(INSTALL_HELPER)) {
        Ok(helper) => helper,
        Err(refusal) => {
            return red(format!(
                "the privilege part exists (`can_ask` is Ok) but the pkexec line needs the install helper, which this build does not list or this machine does not have: `{}`",
                refusal.code()
            ));
        }
    };
    match node.privilege().argv_for(&ElevatedCommand::new(
        &helper,
        PlanId::of_plan(b"a plan of the cases"),
    )) {
        Ok(line)
            if line
                .first()
                .is_some_and(|first| first.to_string_lossy().ends_with("pkexec")) =>
        {
            green("the linux privilege part builds the pkexec line, never run")
        }
        Ok(_) => red("the linux privilege line does not start with pkexec".to_owned()),
        Err(refusal) => red(format!(
            "the linux privilege part refused the install helper: `{}`",
            refusal.code()
        )),
    }
}

fn privilege_web(_: &Install) -> Verdict {
    expect_code(
        "`privilege` on web",
        WebNode.privilege().can_ask(),
        "no-elevation",
    )
}

fn privilege_part_fedora(_: &Install) -> Verdict {
    match this_node().privilege().can_ask() {
        Ok(()) => green(
            "the linux node has a privilege part that can ask (no command built, nothing run)",
        ),
        Err(refusal) => red(format!(
            "the linux node cannot ask for elevation: `{}`",
            refusal.code()
        )),
    }
}

fn clock_boot_web(_: &Install) -> Verdict {
    expect_code(
        "the boot clock on web",
        WebNode.boot_clock().boot_ticks(),
        "no-suspend-count",
    )
}

/// The rows of the group.
pub const ROWS: [Row; 10] = [
    Row {
        id: "platform-peer-fedora",
        check: peer_fedora,
    },
    Row {
        id: "platform-peer-windows",
        check: peer_windows,
    },
    Row {
        id: "platform-peer-web",
        check: peer_web,
    },
    Row {
        id: "platform-privilege-fedora",
        check: privilege_fedora,
    },
    Row {
        id: "platform-privilege-part-fedora",
        check: privilege_part_fedora,
    },
    Row {
        id: "platform-privilege-web",
        check: privilege_web,
    },
    Row {
        id: "platform-clock-boot-web",
        check: clock_boot_web,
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

/// The scan must not lie green: planted branches in every spelling are found, and an exempt node crate, a clean crate, a comment of
/// every kind and a feature named like a system are not.
fn scan_catches_plants(_: &Install) -> Verdict {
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
