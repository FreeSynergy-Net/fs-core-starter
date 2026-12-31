//! Rows of the real start of a frontend: the runtime folder is the opened private folder (a free path is refused), the binary is found by
//! its name in the install folder and judged by the node (a binary outside is refused), the child gets a cleared environment, and its exit
//! is the exit of the frontend.
//!
//! Pattern: Conformance rows - one test per rule; the "window binary" is a small script in a private folder under the target folder.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fs_core_command::FrontendName;
use fs_core_starter::{FrontendExit, FrontendHandle, FrontendRun, SpawnFrontend, WINDOW_BINARY};
use fs_core_value::{CheckedName as _, ProgramName};

fn folder(parent: &Path, name: &str, mode: u32) -> PathBuf {
    let path = parent.join(name);
    std::fs::create_dir(&path).expect("folder");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("chmod");
    path
}

/// A rig: an install binary folder holding the "window binary" with this script, and a private runtime folder.
struct Rig {
    _dir: tempfile::TempDir,
    bin: PathBuf,
    runtime: PathBuf,
}

fn made(script: &str) -> Rig {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("rig");
    let bin = folder(dir.path(), "bin", 0o700);
    let runtime = folder(dir.path(), "run", 0o700);
    let binary = bin.join(WINDOW_BINARY);
    std::fs::write(&binary, script).expect("binary");
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).expect("chmod");
    Rig {
        _dir: dir,
        bin,
        runtime,
    }
}

fn start(rig: &Rig, runtime: &Path) -> Result<Box<dyn FrontendHandle>, &'static str> {
    let node = fs_os_unix_peer::this_node();
    // the starter opens the runtime folder on the node first: a folder that is not private never reaches the start
    let Ok(folder) = node.private_folder().open_private(runtime) else {
        return Err("runtime-not-private");
    };
    SpawnFrontend::new(node, rig.bin.clone(), runtime.to_path_buf())
        .start(
            &ProgramName::parse("contacts").expect("name"),
            &FrontendName::parse("list").expect("name"),
            None,
            &folder,
        )
        .map_err(|refusal| refusal.0)
}

fn exit_of(mut handle: Box<dyn FrontendHandle>) -> FrontendExit {
    let began = Instant::now();
    loop {
        if let Some(exit) = handle.exit() {
            return exit;
        }
        assert!(began.elapsed() < Duration::from_secs(5), "it did not end");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// S-1: a runtime that is not an absolute path, or not a private folder of the person, is refused; nothing is started.
#[test]
fn s1_a_free_runtime_path_is_refused() {
    let rig = made("#!/bin/sh\nexit 0\n");
    // a relative runtime path (the child's XDG_RUNTIME_DIR) is refused even when the folder handle is the real one
    let node = fs_os_unix_peer::this_node();
    let folder = node.private_folder().open_private(&rig.runtime).unwrap();
    let relative = SpawnFrontend::new(node, rig.bin.clone(), PathBuf::from("run")).start(
        &ProgramName::parse("contacts").expect("name"),
        &FrontendName::parse("list").expect("name"),
        None,
        &folder,
    );
    assert_eq!(relative.err().map(|r| r.0), Some("path-not-absolute"));
    std::fs::set_permissions(&rig.runtime, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(start(&rig, &rig.runtime).err(), Some("runtime-not-private"));
}

/// S-2: a binary that is not in the install folder (missing), or whose way others can write, is refused.
#[test]
fn s2_a_binary_outside_the_install_is_refused() {
    let rig = made("#!/bin/sh\nexit 0\n");
    std::fs::remove_file(rig.bin.join(WINDOW_BINARY)).unwrap();
    assert_eq!(start(&rig, &rig.runtime).err(), Some("binary-untrusted"));
    let open = made("#!/bin/sh\nexit 0\n");
    std::fs::set_permissions(&open.bin, std::fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(start(&open, &open.runtime).err(), Some("binary-untrusted"));
}

/// S-3: the child gets a cleared environment: only the runtime folder and what a window needs, never the starter's own variables.
#[test]
fn s3_the_environment_of_the_child_is_cleared() {
    let rig = made("#!/bin/sh\n/usr/bin/env > \"$XDG_RUNTIME_DIR/env.txt\"\nexit 0\n");
    let handle = start(&rig, &rig.runtime).expect("started");
    assert_eq!(exit_of(handle), FrontendExit::Ok);
    let text = std::fs::read_to_string(rig.runtime.join("env.txt")).expect("env of the child");
    let allowed = [
        "XDG_RUNTIME_DIR",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "PWD",
        "SHLVL",
        "OLDPWD",
        "_",
    ];
    for line in text.lines() {
        let name = line.split('=').next().unwrap_or_default();
        assert!(allowed.contains(&name), "the child holds {name}");
    }
    assert!(text.contains(&format!("XDG_RUNTIME_DIR={}", rig.runtime.display())));
    assert!(!text.contains("PATH=") && !text.contains("HOME="));
}

/// S-4: the exit of the child is the exit of the frontend, and a stop ends a running one.
#[test]
fn s4_the_exit_follows_the_child_and_a_stop_ends_it() {
    let usage = made("#!/bin/sh\nexit 2\n");
    assert_eq!(
        exit_of(start(&usage, &usage.runtime).unwrap()),
        FrontendExit::Usage
    );
    let contract = made("#!/bin/sh\nexit 7\n");
    assert_eq!(
        exit_of(start(&contract, &contract.runtime).unwrap()),
        FrontendExit::Contract
    );
    let failed = made("#!/bin/sh\nexit 1\n");
    assert_eq!(
        exit_of(start(&failed, &failed.runtime).unwrap()),
        FrontendExit::Failed
    );
    let long = made("#!/bin/sh\nexec sleep 30\n");
    let mut handle = start(&long, &long.runtime).unwrap();
    assert_eq!(handle.exit(), None);
    handle.stop();
    assert_eq!(exit_of(handle), FrontendExit::Failed);
}

/// S-5: the child is told its program and frontend by name and nothing else: no runtime path in its arguments (it reads `XDG_RUNTIME_DIR`).
#[test]
fn s5_the_child_gets_only_the_program_and_the_frontend() {
    let rig = made("#!/bin/sh\necho \"$@\" > \"$XDG_RUNTIME_DIR/args.txt\"\nexit 0\n");
    let handle = start(&rig, &rig.runtime).expect("started");
    assert_eq!(exit_of(handle), FrontendExit::Ok);
    let text = std::fs::read_to_string(rig.runtime.join("args.txt")).expect("args of the child");
    assert_eq!(text.trim(), "--program contacts --frontend list");
}

/// S-6: the child holds no file handle of the starter: the opened folder, and a listening socket moved far above the shell's own numbers,
/// are close-on-exec and do not show in the child's handle list. (The shell of the rig keeps its own script handles low: 10, 11, 255.)
#[test]
fn s6_the_child_inherits_no_file_handle_of_the_starter() {
    use std::os::fd::AsRawFd as _;
    let rig = made("#!/bin/sh\nls /proc/$$/fd > \"$XDG_RUNTIME_DIR/fds.txt\"\nexit 0\n");
    let listener =
        std::os::unix::net::UnixListener::bind(rig.runtime.join("held.sock")).expect("listener");
    // a duplicate of the listener far above the numbers a shell uses for itself, close-on-exec like every handle of the starter
    let far = rustix::io::fcntl_dupfd_cloexec(&listener, 100).expect("dup");
    let node = fs_os_unix_peer::this_node();
    let held = node
        .private_folder()
        .open_private(&rig.runtime)
        .expect("folder");
    let handle = SpawnFrontend::new(node, rig.bin.clone(), rig.runtime.clone())
        .start(
            &ProgramName::parse("contacts").expect("name"),
            &FrontendName::parse("list").expect("name"),
            None,
            &held,
        )
        .map_err(|refusal| refusal.0)
        .expect("started");
    assert_eq!(exit_of(handle), FrontendExit::Ok);
    let text = std::fs::read_to_string(rig.runtime.join("fds.txt")).expect("fds of the child");
    let child: Vec<i32> = text
        .split_whitespace()
        .filter_map(|fd| fd.parse().ok())
        .collect();
    assert!(
        !child.contains(&far.as_raw_fd()),
        "the child holds the listener"
    );
    let folder = held.handle().as_raw_fd();
    // a shell uses 10, 11 and 255 for itself: only a folder number outside them says something
    if ![10, 11, 255].contains(&folder) && folder > 2 {
        assert!(!child.contains(&folder), "the child holds the folder");
    }
}

/// S-7: the engine is a NAME and the binary is `fs-engine-<name>-window` by one rule: a way, a dash first, last or doubled, an empty or upper-case
/// word is refused and nothing starts; the default engine and the name `blinc` are the same binary; the name of a module binary, a tool or the
/// starter itself only names an `fs-engine-...-window` that is not there, so nothing starts either.
#[test]
fn s7_an_engine_is_a_name_not_a_binary() {
    let rig = made("#!/bin/sh\nexit 0\n");
    let node = fs_os_unix_peer::this_node();
    let folder = node.private_folder().open_private(&rig.runtime).unwrap();
    let spawn = SpawnFrontend::new(node, rig.bin.clone(), rig.runtime.clone());
    let attempt = |engine: Option<&str>| {
        spawn
            .start(
                &ProgramName::parse("contacts").expect("name"),
                &FrontendName::parse("list").expect("name"),
                engine,
                &folder,
            )
            .map(|_| ())
            .map_err(|refusal| refusal.0)
    };
    for bad in [
        "../x",
        "a/b",
        "-x",
        "x-",
        "a--b",
        "",
        "UPPER",
        "fs-engine-blinc-window/x",
    ] {
        assert_eq!(attempt(Some(bad)), Err("engine-name-refused"), "{bad}");
    }
    // other binaries of the install folder are not reachable by a name
    for other in ["fs-core-starter", "fs-core-module", "fs-tool-release"] {
        std::fs::write(rig.bin.join(other), "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(rig.bin.join(other), std::fs::Permissions::from_mode(0o700))
            .unwrap();
        assert_eq!(attempt(Some(other)), Err("binary-untrusted"), "{other}");
    }
    // the default and the name `blinc` are the one window binary
    assert_eq!(attempt(None), Ok(()));
    assert_eq!(attempt(Some("blinc")), Ok(()));
}
