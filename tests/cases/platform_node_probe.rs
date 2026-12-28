//! The probe row of the node: the node and the distro answer come only from the target and the file, never from the environment.
//!
//! Pattern: Table of rows - one function per row; a child process of the runner itself answers under two environments and the parent
//! compares the answers.

use super::platform_os_rows::code;
use crate::runner::install::Install;
use crate::runner::rows::{Verdict, green, red};
use fs_core_os::this_node;
use std::path::Path;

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
