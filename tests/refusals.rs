//! The refusals: bad syntax, an unknown word and a forbidden act give three different exit codes; a program that is not installed, a
//! module that cannot start, a bad or untrusted program file each give their own word.
//!
//! Pattern: Conformance rows - one test per rule.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt as _;

use fs_core_command::{CodeWord, CommandAnswer, Refusal, RefusalCode};
use fs_core_format_command_line::answer_lines;
use fs_core_starter::{Exit, Request};
use support::{Start, arguments, program_text, record, world};

fn idle() -> CommandAnswer {
    CommandAnswer::Record(record())
}

fn request(words: &[&str]) -> Request {
    Request::parse(OsStr::new("fs-core-starter"), &arguments(words)).unwrap()
}

fn run(rig: &support::World, words: &[&str]) -> (Exit, Vec<String>) {
    let outcome = rig.starter().run(&request(words));
    (outcome.exit, outcome.lines)
}

fn answering(code: RefusalCode) -> CommandAnswer {
    CommandAnswer::Refused(Refusal { code, detail: None })
}

/// D-1: bad syntax is refused by the format as `command-line-syntax`; the exit is `Usage`.
#[test]
fn d1_bad_syntax_is_a_syntax_refusal() {
    for words in [
        &["fs:"][..],
        &["fs:tasks.new-task?a=1&a=2"],
        &["https://example.org"],
        &["--act", "--render", "fs:tasks.x"],
        &[],
    ] {
        let refusal = Request::parse(OsStr::new("fs-core-starter"), &arguments(words)).unwrap_err();
        assert_eq!(refusal.code.as_text(), "command-line-syntax", "{words:?}");
        assert_eq!(Exit::of_refusal(&refusal.code), Exit::Usage);
    }
    let refusal = Request::parse(OsStr::new("x"), &arguments(&["fs:"])).unwrap_err();
    assert_eq!(
        answer_lines(&CommandAnswer::Refused(refusal))[0],
        "refused: command-line-syntax"
    );
}

/// D-2: an unknown word, answered by the host, exits `WordUnknown`; a forbidden act exits `Forbidden`; and the three codes differ.
#[test]
fn d2_three_refusals_give_three_exit_codes() {
    let unknown = world(Start::Listens, answering(RefusalCode::WordUnknown));
    let (exit_unknown, lines) = run(&unknown, &["fs:tasks.nope"]);
    assert_eq!(
        (exit_unknown, lines),
        (Exit::WordUnknown, vec!["refused: word-unknown".to_owned()])
    );
    let door = CodeWord::parse("door-denied").unwrap();
    let forbidden = world(Start::Listens, answering(RefusalCode::Door(door)));
    let (exit_forbidden, lines) = run(&forbidden, &["fs:tasks.delete"]);
    assert_eq!(
        (exit_forbidden, lines),
        (Exit::Forbidden, vec!["refused: door-denied".to_owned()])
    );
    let syntax = Request::parse(OsStr::new("x"), &arguments(&["fs:"])).unwrap_err();
    let codes = [
        Exit::of_refusal(&syntax.code).code(),
        exit_unknown.code(),
        exit_forbidden.code(),
    ];
    assert_eq!(codes, [2, 3, 4]);
}

/// D-3: a program that is not installed is told by name and exits `NotInstalled`; nothing is started.
#[test]
fn d3_a_program_that_is_not_installed() {
    let rig = world(Start::Listens, idle());
    let (exit, lines) = run(&rig, &["tasks"]);
    assert_eq!(
        (exit, lines),
        (
            Exit::NotInstalled,
            vec!["program-not-installed: tasks".to_owned()]
        )
    );
    assert_eq!(rig.starts(), 0);
}

/// D-4: a module that cannot be started, or is not installed, exits `ModuleFailed` and names the module; no window opens.
#[test]
fn d4_a_module_that_cannot_start() {
    let rig = world(Start::Fails, idle());
    rig.tasks();
    let (exit, lines) = run(&rig, &["tasks"]);
    assert_eq!(
        (exit, lines),
        (
            Exit::ModuleFailed,
            vec!["module-unreachable: task".to_owned()]
        )
    );
    assert_eq!(rig.window_count(), 0);

    let rig = world(Start::Listens, idle());
    rig.program(
        "tasks",
        &program_text("tasks", &["ghost"], &[("board", true)]),
    );
    let (exit, lines) = run(&rig, &["tasks"]);
    assert_eq!(
        (exit, lines),
        (
            Exit::ModuleFailed,
            vec!["module-not-installed: ghost".to_owned()]
        )
    );
}

/// D-5: a program file the format refuses is `program-file-syntax`; the exit is `Usage`.
#[test]
fn d5_a_program_file_with_bad_syntax() {
    let rig = world(Start::Listens, idle());
    rig.program("tasks", "format = \"fs-program/1\"\nunknown = 1\n");
    let (exit, lines) = run(&rig, &["tasks"]);
    assert_eq!(exit, Exit::Usage);
    assert_eq!(lines[0], "refused: program-file-syntax");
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

/// D-7: only a program can be rendered in a window here; any other render target is refused.
#[test]
fn d7_only_a_program_is_rendered() {
    let rig = world(Start::Listens, idle());
    let (exit, lines) = run(&rig, &["--render", "fs:tasks.list"]);
    assert_eq!(
        (exit, lines),
        (Exit::Usage, vec!["render-target-unsupported".to_owned()])
    );
}

/// D-8: `--dev-install` without a folder, or twice, is a syntax refusal.
#[test]
fn d8_the_install_option_is_checked() {
    for words in [
        &["tasks", "--dev-install"][..],
        &["--dev-install", "a", "--dev-install", "b", "tasks"],
    ] {
        let refusal = Request::parse(OsStr::new("x"), &arguments(words)).unwrap_err();
        assert_eq!(refusal.code.as_text(), "command-line-syntax");
    }
    let request = Request::parse(
        OsStr::new("x"),
        &arguments(&["--dev-install", "/srv/x", "tasks"]),
    )
    .unwrap();
    assert_eq!(request.install().unwrap().to_str(), Some("/srv/x"));
    assert_eq!(request.program().as_deref(), Some("tasks"));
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
