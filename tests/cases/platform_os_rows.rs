//! The platform rows of the distro, the harmony node, the pid source and the caller half of "away is a refusal".
//!
//! Pattern: Table of rows - one function per row. The distro rows read the real `/usr/lib/os-release` of the machine with their OWN small
//! reader (the OS crate's reader is private) and compare the answer of the node with it, so a node that ignores the file is red on
//! the machine where the answer differs. Known limit: a machine of one distro shows only that distro's half of the row.

use crate::runner::install::Install;
use crate::runner::rows::{Verdict, green, not_wired, red};
use fs_core_os::{HarmonyNode, OsNode, Refusal, WebNode, WindowsNode, this_node};
use std::os::fd::AsFd as _;
use std::path::Path;

fn code<T>(answer: Result<T, Refusal>) -> &'static str {
    answer.err().map_or("answered", Refusal::code)
}

/// The package tools of every distro the node knows, with the distro word.
const PACKAGE_TOOLS: [(&str, &[&str]); 3] = [
    ("fedora", &["/usr/bin/rpm", "/usr/bin/dnf5"]),
    ("debian", &["/usr/bin/dpkg", "/usr/bin/apt-get"]),
    ("arch", &["/usr/bin/pacman"]),
];

/// The distro word the file names (`ID`, then `ID_LIKE`), the way the rows know it; `None` for anything else.
fn distro_of_machine() -> Option<&'static str> {
    let text = std::fs::read_to_string("/usr/lib/os-release").ok()?;
    let value = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .map(|raw| raw.trim().trim_matches('"').to_owned())
    };
    let id = value("ID=")?;
    let like = value("ID_LIKE=").unwrap_or_default();
    let words = std::iter::once(id.as_str()).chain(like.split(' '));
    words.into_iter().find_map(|word| {
        PACKAGE_TOOLS
            .iter()
            .map(|(name, _)| *name)
            .find(|name| *name == word)
    })
}

pub fn distro_unknown(_: &Install) -> Verdict {
    if !cfg!(target_os = "linux") {
        return not_wired("the distro rows run on a linux machine");
    }
    let node = this_node();
    let Some(known) = distro_of_machine() else {
        let got = code(
            node.trusted_program()
                .trust_tool(Path::new("/usr/bin/pkexec")),
        );
        return if got == "unknown-distro" {
            green(
                "this machine's os-release names no known distro: `trusted_program` answers `unknown-distro`",
            )
        } else {
            red(format!(
                "an unknown distro must answer `unknown-distro`, the node answered `{got}`"
            ))
        };
    };
    let got = code(
        node.trusted_program()
            .trust_tool(Path::new("/usr/bin/pkexec")),
    );
    if got == "unknown-distro" {
        return red(format!(
            "the machine is `{known}` but the node answers `unknown-distro`"
        ));
    }
    green(&format!(
        "this machine is `{known}`: the node reads it and does not answer `unknown-distro` (it answered `{got}` for the prompt tool)"
    ))
}

pub fn unknown_distro_installs_nothing(_: &Install) -> Verdict {
    if !cfg!(target_os = "linux") {
        return not_wired("the distro rows run on a linux machine");
    }
    let node = this_node();
    if code(node.package_system().systems()) == "answered" {
        return red("the linux node answers a package system by itself: nothing may install before the plan door".to_owned());
    }
    let machine = distro_of_machine();
    for (distro, tools) in PACKAGE_TOOLS {
        for tool in tools {
            let got = code(node.trusted_program().trust_tool(Path::new(tool)));
            let wrong = match machine {
                None => got != "unknown-distro",
                Some(own) if own != distro => got != "not-trusted",
                Some(_) => got == "unknown-distro",
            };
            if wrong {
                return red(format!(
                    "`{tool}` ({distro}) on this machine ({}) answered `{got}`",
                    machine.unwrap_or("unknown")
                ));
            }
        }
    }
    green(
        "the other distros' package tools are `not-trusted` (an unknown distro: `unknown-distro` for all), and the package system part is away",
    )
}

pub fn harmony_not_linux(_: &Install) -> Verdict {
    let node = HarmonyNode;
    if node.name() != "harmony" {
        return red(format!("the harmony node is named `{}`", node.name()));
    }
    let Ok((one, _two)) = std::os::unix::net::UnixStream::pair() else {
        return red("no local socket pair".to_owned());
    };
    let answers = [
        ("peer", code(node.peer().peer_of(one.as_fd()))),
        (
            "trusted_program",
            code(
                node.trusted_program()
                    .trust_tool(Path::new("/usr/bin/pkexec")),
            ),
        ),
        (
            "trusted_path",
            code(node.trusted_path().judge(
                Path::new("/usr/bin"),
                &fs_core_os::PathFloor::Person,
                fs_core_os::PathTarget::Folder,
            )),
        ),
        ("boot_clock", code(node.boot_clock().boot_ticks())),
        ("package_system", code(node.package_system().systems())),
    ];
    for (part, got) in answers {
        if got != "not-answered" {
            return red(format!(
                "harmony `{part}` answered `{got}`, not `not-answered`: harmony gets no linux answer"
            ));
        }
    }
    green(
        "the harmony node is its own node: every part asked is away (`not-answered`), never the linux answer",
    )
}

pub fn peer_pid_source(_: &Install) -> Verdict {
    let Ok((one, _two)) = std::os::unix::net::UnixStream::pair() else {
        return red("no local socket pair".to_owned());
    };
    for (name, node) in [
        ("web", &WebNode as &dyn OsNode),
        ("windows", &WindowsNode),
        ("harmony", &HarmonyNode),
    ] {
        if !matches!(node.peer().peer_of(one.as_fd()), Err(Refusal::Away(_))) {
            return red(format!(
                "`{name}` gave peer facts although it has no pid source: a door seat would be accepted"
            ));
        }
    }
    if !cfg!(target_os = "linux") {
        return green(
            "web, windows and harmony give no peer facts (away): a door seat on them is refused; the linux half runs on linux",
        );
    }
    match this_node().peer().peer_of(one.as_fd()) {
        Ok(facts) if facts.pid == std::process::id() => green(
            "linux reads the pid of the local link from the kernel; web, windows and harmony are away (no pid: a door seat is refused). The apple pid row needs a mac runner",
        ),
        other => red(format!(
            "the linux pid is wrong or missing: {}",
            other.map_or_else(|e| e.code().to_owned(), |_| "another pid".to_owned())
        )),
    }
}

/// The caller half: the connector reads the node ONLY through `this_node()`, its dev seam exists only under the fake cfg, and a CI job builds
/// and runs the rows of that seam. The CI job is searched in the workflows of the connector repo; none = red (A4 must M1).
pub fn away_is_refusal(_: &Install) -> Verdict {
    let Some(list) = std::env::var_os("FS_CASES_CORE_REPOS") else {
        return not_wired(
            "set FS_CASES_CORE_REPOS (the checkout folders of the core repos): the source guard reads the connector's accept",
        );
    };
    let Some(repo) = std::env::split_paths(&list).find(|repo| {
        repo.join("crates/fs-connection-local/src/accept.rs")
            .is_file()
    }) else {
        return not_wired("no listed repo holds crates/fs-connection-local/src/accept.rs");
    };
    let Ok(source) = std::fs::read_to_string(repo.join("crates/fs-connection-local/src/accept.rs"))
    else {
        return red("accept.rs cannot be read".to_owned());
    };
    let flat: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
    if !flat.contains("pub fn accept(link: &Link) -> Result<Accepted, AcceptRefused> { accept_on(fs_core_os::this_node(), link) }") {
        return red("the public `accept` is not exactly `accept_on(fs_core_os::this_node(), link)`: the node must come only from this_node()".to_owned());
    }
    let seam = "pub fn accept_with_node(";
    let Some(at) = flat.find(seam) else {
        return red("the dev seam `accept_with_node` is gone: the behavioural rows have no way to script a node".to_owned());
    };
    if !flat[..at].trim_end().ends_with("#[cfg(fs_core_os_fake)]") {
        return red("`accept_with_node` is reachable without `#[cfg(fs_core_os_fake)]`".to_owned());
    }
    if flat.matches("fs_core_os::this_node()").count() != 1 || flat.contains("pub fn accept_on") {
        return red("accept reads the node by another way than the one `this_node()` call, or `accept_on` is public".to_owned());
    }
    let ci = workflow_text(&repo);
    if !ci.contains("fs_core_os_fake") {
        return red("the source guard holds, but no CI job of the connector repo builds with `--cfg fs_core_os_fake` and runs its `fake_rows`: the behavioural proof (the rows of `accept_with_node` with Away parts) is never run in CI".to_owned());
    }
    green(
        "accept reads the node only through this_node(), the seam exists only under the fake cfg, and a CI job runs the fake rows",
    )
}

fn workflow_text(repo: &Path) -> String {
    let mut text = String::new();
    if let Ok(entries) = std::fs::read_dir(repo.join(".github/workflows")) {
        for entry in entries.flatten() {
            text.push_str(&std::fs::read_to_string(entry.path()).unwrap_or_default());
        }
    }
    text
}

/// The child side of `node_from_target_only`: when the runner is started with this variable, it prints what the node of this build says
/// and nothing else, then exits. The answer of the node must not depend on anything the parent sets around it.
pub fn probe_and_exit() {
    if std::env::var_os("FS_CASES_NODE_PROBE").is_none() {
        return;
    }
    let node = this_node();
    let program = code(
        node.trusted_program()
            .trust_tool(Path::new("/usr/bin/pkexec")),
    );
    let package = code(node.package_system().systems());
    println!("{} {program} {package}", node.name());
    std::process::exit(0);
}

fn probe(extra: &[(&str, &str)]) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut command = std::process::Command::new(exe);
    command
        .env_clear()
        .env("FS_CASES_NODE_PROBE", "1")
        .env("PATH", "/usr/bin");
    for (key, value) in extra {
        command.env(key, value);
    }
    let out = command.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("the probe child ended with {}", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// The node and the distro answer come only from the target and the root-owned file: a child with a hostile environment (another OS and
/// distro named in every spelling a setting could use) answers exactly what a child with an empty environment answers.
pub fn node_from_target_only(_: &Install) -> Verdict {
    let clean = match probe(&[]) {
        Ok(answer) => answer,
        Err(why) => return red(why),
    };
    let hostile = [
        ("FS_NODE", "windows"),
        ("FS_OS", "windows"),
        ("FS_DISTRO", "debian"),
        ("OS", "Windows_NT"),
        ("ID", "debian"),
        ("ID_LIKE", "debian"),
        ("CARGO_CFG_TARGET_OS", "windows"),
        ("TARGET", "x86_64-pc-windows-msvc"),
        ("XDG_CURRENT_DESKTOP", "windows"),
        ("OSTYPE", "msys"),
    ];
    let changed = match probe(&hostile) {
        Ok(answer) => answer,
        Err(why) => return red(why),
    };
    if clean != changed {
        return red(format!(
            "the node answered `{clean}` with an empty environment and `{changed}` with another OS and distro named in the environment"
        ));
    }
    let wanted = if cfg!(target_os = "linux") {
        "linux"
    } else {
        clean.split(' ').next().unwrap_or("")
    };
    if clean.split(' ').next() != Some(wanted) {
        return red(format!(
            "the node of this build is `{clean}`, not `{wanted}`"
        ));
    }
    green(&format!(
        "a child with an empty environment and one naming another OS and distro in ten spellings gets the same answer (`{clean}`): the node comes from the target and the file only"
    ))
}
