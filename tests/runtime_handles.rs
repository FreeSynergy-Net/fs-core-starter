//! Rows of the one runtime folder: the child's `XDG_RUNTIME_DIR` is the folder the claim opened (K4), and the handles the starter holds while a
//! frontend runs - the opened folder and the instance listener the claim made - are close-on-exec, asked of the kernel directly (M2b, K5).
//!
//! Pattern: Conformance rows over the REAL start of the frontend (`SpawnFrontend`), the window binary being a small script.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use fs_core_starter::{Request, SpawnFrontend, WINDOW_BINARY};
use support::{arguments, program_text, world};

/// The kernel's own flags of the handle `number` of this process (the octal `flags:` of its fdinfo).
fn flags(number: &str) -> Option<u32> {
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{number}")).ok()?;
    let text = info.lines().find_map(|line| line.strip_prefix("flags:"))?;
    u32::from_str_radix(text.trim(), 8).ok()
}

/// `O_CLOEXEC`, the flag the kernel reports for `FD_CLOEXEC`.
const CLOSE_ON_EXEC: u32 = 0o200_0000;

/// The inode of the unix socket that listens at a path ending with `name`, from the kernel's table (the claim binds through the handle of
/// the folder, so the table shows a path of the handle, not the folder's own).
fn listening_inode(name: &str) -> Option<String> {
    let table = std::fs::read_to_string("/proc/net/unix").ok()?;
    table.lines().find_map(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        (fields.len() >= 8 && fields[7].ends_with(name)).then(|| fields[6].to_owned())
    })
}

fn waited(path: &Path) -> String {
    let began = Instant::now();
    loop {
        if let Ok(text) = std::fs::read_to_string(path)
            && !text.is_empty()
        {
            return text;
        }
        assert!(began.elapsed() < Duration::from_secs(10), "no window");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What the starter shows while the window runs: the child's runtime is the claimed folder (K4); every handle of this process that names the
/// folder or the claim's listener is close-on-exec (M2b, K5). The failure is a text, so the caller can end the program first.
fn look(runtime: &Path, given: &Path) -> Result<(), String> {
    let seen = waited(&runtime.join("seen.txt"));
    if Path::new(seen.trim()) != given {
        return Err(format!("the child names {}", seen.trim()));
    }
    let socket = listening_inode("/handles.window.sock").ok_or("the claim does not listen")?;
    let (mut folders, mut listeners) = (0, 0);
    for entry in std::fs::read_dir("/proc/self/fd").map_err(|e| e.to_string())? {
        let number = entry
            .map_err(|e| e.to_string())?
            .file_name()
            .to_string_lossy()
            .into_owned();
        let Ok(target) = std::fs::read_link(format!("/proc/self/fd/{number}")) else {
            continue;
        };
        let is_folder = target == runtime;
        let is_listener = target.to_string_lossy() == format!("socket:[{socket}]");
        if is_folder || is_listener {
            folders += usize::from(is_folder);
            listeners += usize::from(is_listener);
            let held = flags(&number).ok_or("no flags")?;
            if held & CLOSE_ON_EXEC == 0 {
                return Err(format!("handle {number} is inheritable"));
            }
        }
    }
    if folders >= 1 && listeners == 1 {
        Ok(())
    } else {
        Err(format!("{folders} folders, {listeners} listeners"))
    }
}

/// K4 + M2b + K5: the window of a real start sees `XDG_RUNTIME_DIR` = the folder of the claim (its instance socket is there), and while it
/// runs every handle of this process that names that folder or that listener is close-on-exec.
#[test]
fn the_child_runtime_is_the_claimed_folder_and_the_held_handles_are_close_on_exec() {
    let rig = world(
        support::Start::Listens,
        fs_core_command::CommandAnswer::Record(support::record()),
    );
    let bin = rig.dir.path().join("bin");
    support::private(&bin);
    let binary = bin.join(WINDOW_BINARY);
    std::fs::write(
        &binary,
        "#!/bin/sh\necho \"$XDG_RUNTIME_DIR\" > \"$XDG_RUNTIME_DIR/seen.txt\"\nwhile [ ! -e \"$XDG_RUNTIME_DIR/go\" ]; do sleep 0.02; done\nexit 0\n",
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o700)).unwrap();
    rig.program("handles", &program_text("handles", &[], &[("page", true)]));
    let spawn = SpawnFrontend::new(
        fs_os_unix_peer::this_node(),
        bin.clone(),
        rig.runtime.clone(),
    );
    let runtime = std::fs::canonicalize(&rig.runtime).unwrap();
    std::thread::scope(|scope| {
        let starter = rig.starter_over(&spawn);
        let request = Request::parse(OsStr::new("fs-handles"), &arguments(&[])).unwrap();
        let running = scope.spawn(move || starter.run(&request));
        let checked = look(&runtime, &rig.runtime);
        // always end the window and the program, so a failed look never leaves the starter waiting
        std::fs::write(runtime.join("go"), "go").unwrap();
        rig.quit("handles");
        let outcome = running.join().unwrap();
        assert_eq!(checked, Ok(()));
        assert_eq!(outcome, fs_core_starter::Outcome::done());
    });
}
