//! Case 1 (detach): closing the frontend does not end the program. The modules keep running in the starter process, a later start of
//! the same program starts a frontend again in the same process, and the program ends only when it is quit (`--quit`).
//!
//! Pattern: Conformance rows - one test per rule; the module services, the frontends and the door are fakes.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;
use std::time::{Duration, Instant};

use fs_core_command::CommandAnswer;
use fs_core_starter::{Exit, Outcome, Request};
use support::{Start, World, arguments, record, world};

fn idle() -> CommandAnswer {
    CommandAnswer::Record(record())
}

fn request(words: &[&str]) -> Request {
    Request::parse(OsStr::new("fs-core-starter"), &arguments(words)).unwrap()
}

/// Waits until `count` frontends run after an end left fewer.
fn shows(rig: &World, count: usize) {
    let began = Instant::now();
    while rig.window_count() != count {
        assert!(
            began.elapsed() < Duration::from_secs(5),
            "{count} frontends expected"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// D-1: a frontend that ended with `Ok` detaches: the start does not return, the module is not started again and not stopped.
#[test]
fn d1_an_ended_frontend_keeps_the_program_running() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let running = scope.spawn(|| starter.run(&request(&["tasks"])));
        rig.close_all(1);
        shows(&rig, 0);
        std::thread::sleep(Duration::from_millis(150));
        assert!(
            !running.is_finished(),
            "the program ended with its frontend"
        );
        assert_eq!(rig.starts(), 1);
        rig.quit("tasks");
        assert_eq!(running.join().unwrap(), Outcome::done());
    });
}

/// D-2: a later start of the same program starts a frontend again in the SAME process: no second module start, one more frontend.
#[test]
fn d2_a_later_start_starts_a_frontend_again_in_the_same_process() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let running = scope.spawn(|| starter.run(&request(&["tasks"])));
        rig.close_all(1);
        shows(&rig, 0);
        assert_eq!(starter.run(&request(&["tasks"])), Outcome::done());
        rig.windows(1);
        assert_eq!(rig.frontends.started(), 2);
        assert_eq!(rig.starts(), 1);
        rig.end(1, &["tasks"]);
        assert_eq!(running.join().unwrap().exit, Exit::Ok);
    });
}

/// D-3: a quit with no program running starts nothing and says so.
#[test]
fn d3_a_quit_finds_nobody_to_quit() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let outcome = rig.starter().run(&request(&["tasks", "--quit"]));
    assert_eq!(
        (outcome.exit, outcome.lines),
        (Exit::Failed, vec!["not-running".to_owned()])
    );
    assert_eq!((rig.starts(), rig.frontends.started()), (0, 0));
}

/// D-4: a quit while a frontend runs asks it to end and ends the program.
#[test]
fn d4_a_quit_with_a_frontend_running_ends_the_program() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let running = scope.spawn(|| starter.run(&request(&["tasks"])));
        rig.windows(1);
        rig.quit("tasks");
        assert_eq!(running.join().unwrap(), Outcome::done());
        // the frontend was asked to end, not just dropped
        assert_eq!(rig.window_count(), 0);
        assert_eq!(
            rig.frontends.runs.lock().unwrap()[0]
                .stopped
                .load(std::sync::atomic::Ordering::SeqCst),
            1
        );
    });
}
