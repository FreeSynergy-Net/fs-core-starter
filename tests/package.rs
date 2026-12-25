//! The package of a program: a folder or file that is untrusted, a link, a file over the bound and a FIFO in place of `program.toml` are
//! each refused before they are read, and never block.
//!
//! Pattern: Conformance rows - one test per rule.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt as _;

use fs_core_command::CommandAnswer;
use fs_core_starter::{Exit, Request};
use support::{Start, arguments, record, world};

fn idle() -> CommandAnswer {
    CommandAnswer::Record(record())
}

fn run(rig: &support::World, words: &[&str]) -> (Exit, Vec<String>) {
    let request = Request::parse(OsStr::new("fs-core-starter"), &arguments(words)).unwrap();
    let outcome = rig.starter().run(&request);
    (outcome.exit, outcome.lines)
}

/// D-6: a package folder or file that is writable by others, a linked file and a file over 64 KiB are refused before they are read.
#[test]
fn d6_an_untrusted_package_is_refused() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let home = rig.install.join("tasks");
    std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o775)).unwrap();
    assert_eq!(
        run(&rig, &["tasks"]),
        (Exit::Failed, vec!["package-untrusted".to_owned()])
    );
    std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o755)).unwrap();

    let file = home.join("program.toml");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).unwrap();
    assert_eq!(
        run(&rig, &["tasks"]),
        (Exit::Failed, vec!["package-untrusted".to_owned()])
    );
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();

    std::fs::rename(&file, home.join("real.toml")).unwrap();
    std::os::unix::fs::symlink(home.join("real.toml"), &file).unwrap();
    assert_eq!(
        run(&rig, &["tasks"]),
        (Exit::Failed, vec!["package-untrusted".to_owned()])
    );
    std::fs::remove_file(&file).unwrap();

    std::fs::write(&file, vec![b'#'; 64 * 1024 + 1]).unwrap();
    assert_eq!(
        run(&rig, &["tasks"]),
        (Exit::Failed, vec!["package-too-large".to_owned()])
    );
    assert_eq!(rig.starts(), 0);
}

/// D-9: a FIFO in place of `program.toml` is refused at once; the open does not wait for a writer.
#[test]
fn d9_a_fifo_in_place_of_the_program_file_is_refused_without_a_hang() {
    use rustix::fs::{CWD, FileType, Mode, mknodat};
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let file = rig.install.join("tasks/program.toml");
    std::fs::remove_file(&file).unwrap();
    mknodat(CWD, &file, FileType::Fifo, Mode::from_raw_mode(0o644), 0).unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| sender.send(run(&rig, &["tasks"])).unwrap());
        let done = receiver.recv_timeout(std::time::Duration::from_secs(5));
        assert_eq!(
            done.expect("the start hung on a FIFO"),
            (Exit::Failed, vec!["package-untrusted".to_owned()])
        );
    });
}

/// D-10: a FIFO where the package folder is expected is refused at once, without a hang.
#[test]
fn d10_a_fifo_in_place_of_the_package_folder_is_refused_without_a_hang() {
    use rustix::fs::{CWD, FileType, Mode, mknodat};
    let rig = world(Start::Listens, idle());
    mknodat(
        CWD,
        rig.install.join("tasks"),
        FileType::Fifo,
        Mode::from_raw_mode(0o644),
        0,
    )
    .unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        scope.spawn(|| sender.send(run(&rig, &["tasks"])).unwrap());
        let done = receiver.recv_timeout(std::time::Duration::from_secs(5));
        assert_eq!(
            done.expect("the start hung on a FIFO"),
            (Exit::Failed, vec!["package-untrusted".to_owned()])
        );
    });
}
