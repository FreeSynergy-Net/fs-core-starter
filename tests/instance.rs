//! Case 3: one frontend per program. A second start of the same program connects to the instance socket, hands over its words and ends; a
//! start of ANOTHER program starts a frontend of its own.
//!
//! Pattern: Conformance rows - one test per rule; real Unix sockets in a private temporary runtime folder, the frontends are fakes.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;
use std::os::unix::net::UnixListener;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fs_core_command::CommandAnswer;
use fs_core_starter::instance::{Cause, Check, Claim, SOCKET_SUFFIX, claim};
use fs_core_starter::{Exit, Outcome, Request};
use support::{Start, arguments, name, private, program_text, record, world};

fn request(word: &str) -> Request {
    Request::parse(OsStr::new("fs-core-starter"), &arguments(&[word])).unwrap()
}

fn idle() -> CommandAnswer {
    CommandAnswer::Record(record())
}

const WAIT: Duration = Duration::from_secs(2);

fn is_a_start(words: &[String]) -> bool {
    words.first().is_some_and(|word| word == "fs:program/notes")
}

fn check() -> Check {
    Arc::new(is_a_start)
}

/// C-1: a second start of the same program ends at once, starts no second frontend, starts no module again, and the first frontend is raised.
#[test]
fn c1_a_second_start_of_the_same_program_hands_over_and_ends() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| starter.run(&request("tasks")));
        rig.windows(1);
        let second = starter.run(&request("tasks"));
        assert_eq!(second, Outcome::done());
        assert_eq!(rig.frontends.running().len(), 1);
        assert_eq!(rig.frontends.started(), 1);
        assert_eq!(rig.starts(), 1);
        let began = Instant::now();
        while rig.frontends.raises() == 0 {
            assert!(began.elapsed() < WAIT, "the frontend was not raised");
            std::thread::sleep(Duration::from_millis(2));
        }
        rig.end(1, &["tasks"]);
        assert_eq!(first.join().unwrap().exit, Exit::Ok);
    });
}

/// C-2: a start of ANOTHER program, while a frontend runs, starts a frontend of its own (one process per program).
#[test]
fn c2_another_program_starts_its_own_frontend() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    rig.program("notes", &program_text("notes", &[], &[("page", true)]));
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| starter.run(&request("tasks")));
        rig.windows(1);
        let second = scope.spawn(|| starter.run(&request("notes")));
        let runs = rig.windows(2);
        assert_eq!(rig.frontends.started(), 2);
        let mut programs: Vec<String> = runs.iter().map(|run| run.program.to_string()).collect();
        programs.sort();
        assert_eq!(programs, ["notes", "tasks"]);
        rig.end(2, &["tasks", "notes"]);
        assert_eq!(first.join().unwrap().exit, Exit::Ok);
        assert_eq!(second.join().unwrap().exit, Exit::Ok);
    });
}

/// C-3: the socket of the program is gone when the program has ended (a closed frontend only detaches).
#[test]
fn c3_the_socket_is_removed_when_the_program_ends() {
    let rig = world(Start::Listens, idle());
    rig.program("notes", &program_text("notes", &[], &[("page", true)]));
    let starter = rig.starter();
    let socket = rig.runtime.join(format!("notes{SOCKET_SUFFIX}"));
    std::thread::scope(|scope| {
        let first = scope.spawn(|| starter.run(&request("notes")));
        rig.windows(1);
        assert!(socket.exists());
        rig.close_all(1);
        // the frontend is gone, the program is not: the socket stays until the program is quit
        std::thread::sleep(Duration::from_millis(100));
        assert!(socket.exists());
        rig.quit("notes");
        first.join().unwrap();
    });
    assert!(!socket.exists());
}

/// C-4: a socket file nobody listens on (a start that died) is replaced; the start is the first instance.
#[test]
fn c4_a_left_over_socket_is_replaced() {
    let rig = world(Start::Listens, idle());
    rig.program("notes", &program_text("notes", &[], &[("page", true)]));
    drop(UnixListener::bind(rig.runtime.join(format!("notes{SOCKET_SUFFIX}"))).unwrap());
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| starter.run(&request("notes")));
        rig.end(1, &["notes"]);
        assert_eq!(first.join().unwrap().exit, Exit::Ok);
    });
}

/// C-5: words the running frontend does not read as a start are refused (`accepted = false`), and nothing is queued.
#[test]
fn c5_words_that_are_no_start_are_not_taken() {
    let rig = world(Start::Listens, idle());
    let Claim::First(serving) = claim(
        fs_os_unix_peer::this_node(),
        &rig.runtime,
        &name("notes"),
        &[],
        &check(),
        WAIT,
    ) else {
        panic!("the first claim serves");
    };
    let words = arguments(&["fs:tasks.delete-all"]);
    assert!(matches!(
        claim(
            fs_os_unix_peer::this_node(),
            &rig.runtime,
            &name("notes"),
            &words,
            &check(),
            WAIT
        ),
        Claim::HandedOver(false)
    ));
    assert!(serving.starts.try_recv().is_err());
    let words = arguments(&["fs:program/notes"]);
    assert!(matches!(
        claim(
            fs_os_unix_peer::this_node(),
            &rig.runtime,
            &name("notes"),
            &words,
            &check(),
            WAIT
        ),
        Claim::HandedOver(true)
    ));
    assert_eq!(serving.starts.recv_timeout(WAIT).unwrap(), words);
}

/// C-6: a runtime folder that is not private gives no single-instance place, and NO frontend starts (the start is refused before any module).
#[test]
fn c6_a_runtime_folder_that_is_not_private_starts_nothing() {
    let rig = world(Start::Listens, idle());
    std::fs::set_permissions(
        &rig.runtime,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    assert!(matches!(
        claim(
            fs_os_unix_peer::this_node(),
            &rig.runtime,
            &name("notes"),
            &[],
            &check(),
            WAIT
        ),
        Claim::Unavailable(Cause::RuntimeNotPrivate)
    ));
    rig.program("notes", &program_text("notes", &[], &[("page", true)]));
    let outcome = rig.starter().run(&request("notes"));
    assert_eq!(
        (outcome.exit, outcome.lines),
        (Exit::Failed, vec!["runtime-dir-not-private".to_owned()])
    );
    assert_eq!((rig.starts(), rig.frontends.started()), (0, 0));
    let _ = private;
}
