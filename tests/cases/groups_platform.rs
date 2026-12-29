//! Group `platform-`: the same part asked on fedora, windows and web, plus an apple compile-only row. OS behaviour lives as parts on
//! the OS node objects (os, unix, linux, fedora, windows, web, apple), never as `if`/`else` or `cfg` branches in core code. Most rows
//! are red and name the part that is not wired; no row is faked. Two rows are real: a scan of the core crates' source for OS branches
//! (`cfg_scan.rs`) and a row that plants every spelling of such a branch to prove the scan does not lie green.
//!
//! Which rows could turn green only through a `cfg` branch in core code: none is accepted; such a row stays red and the table says so.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::runner::install::Install;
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
        check: crate::runner::platform_scan::no_cfg_in_core,
    },
    Row {
        id: "platform-cfg-scan-catches-plants",
        check: crate::runner::platform_scan::scan_catches_plants,
    },
];
