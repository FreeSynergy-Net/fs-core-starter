//! Case 1: render a program. The package is found, its program file read, the modules of the file started by the module host and ONE
//! window opened through the compositor contract, with the start frontend and the actor of the stamp; the exit is the exit of the window.
//!
//! Pattern: Conformance rows - one test per rule; the module services, the compositor and the door are fakes.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;

use fs_compositor_contract::WindowExit;
use fs_compositor_contract::{ActorRef, Engine as _, FrontendRef};
use fs_core_command::CommandAnswer;
use fs_core_command::FrontendName;
use fs_core_starter::Names as _;
use fs_core_starter::{Exit, Outcome, Request};
use support::ports::{FakeNames, Recording, person};
use support::{Start, World, arguments, record, world};

fn idle() -> CommandAnswer {
    CommandAnswer::Record(record())
}

/// Runs the start `called` + `words` in a thread, closes the window the fake compositor shows, and gives the outcome and the window.
fn started(
    rig: &World,
    called: &str,
    words: &[&str],
) -> (Outcome, fs_compositor_contract::WindowStatus) {
    let request = Request::parse(OsStr::new(called), &arguments(words)).unwrap();
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let running = scope.spawn(|| starter.run(&request));
        let window = rig.windows(1).remove(0);
        rig.engine.close(window.window).unwrap();
        // a closed window only detaches: the program is quit as its own word
        if let Some(program) = request.program() {
            rig.quit(&program.to_string());
        }
        (running.join().unwrap(), window)
    })
}

fn frontend(program: &str, name: &str) -> FrontendRef {
    FakeNames
        .frontend(&support::name(program), &FrontendName::parse(name).unwrap())
        .unwrap()
}

/// B-1: `tasks` opens ONE window with the start frontend of the program file and the actor of the stamp; the exit is `Ok`.
#[test]
fn b1_a_program_name_opens_one_window_with_the_start_frontend() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let (outcome, window) = started(&rig, "fs-core-starter", &["tasks"]);
    assert_eq!(outcome, Outcome::done());
    assert_eq!(Recording::count(&rig.engine.opens), 1);
    assert_eq!(Recording::count(&rig.engine.targets), 0);
    assert_eq!(window.actor, ActorRef(person()));
    assert_eq!(window.frontend, frontend("tasks", "board"));
}

/// B-2: the call name `fs-tasks` is the same as the bare word `tasks`.
#[test]
fn b2_the_call_name_is_the_program() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let (outcome, window) = started(&rig, "/usr/bin/fs-tasks", &[]);
    assert_eq!(outcome.exit, Exit::Ok);
    assert_eq!(window.frontend, frontend("tasks", "board"));
    assert_eq!(Recording::count(&rig.engine.opens), 1);
}

/// B-3: the modules of the program file are started by the module host, once each.
#[test]
fn b3_the_modules_of_the_file_are_started_once() {
    let rig = world(Start::Listens, idle());
    rig.module("task");
    rig.module("planning");
    rig.program(
        "tasks",
        &support::program_text("tasks", &["task", "planning"], &[("board", true)]),
    );
    started(&rig, "fs-core-starter", &["tasks"]);
    assert_eq!(rig.starts(), 2);
    let specs = rig.seen.specs.lock().unwrap();
    let names: Vec<String> = specs.iter().map(|spec| spec.module.to_string()).collect();
    assert_eq!(names, ["task", "planning"]);
}

/// B-4: an explicit `?frontend=` opens that frontend; the start frontend of the file is not used.
#[test]
fn b4_an_explicit_frontend_wins() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let (outcome, window) = started(&rig, "fs-core-starter", &["fs:program/tasks?frontend=list"]);
    assert_eq!(outcome.exit, Exit::Ok);
    assert_eq!(window.frontend, frontend("tasks", "list"));
}

/// B-5: a frontend the file does not list is refused before anything starts.
#[test]
fn b5_an_unknown_frontend_is_refused_before_anything_starts() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let request = Request::parse(
        OsStr::new("fs-core-starter"),
        &arguments(&["fs:program/tasks?frontend=nope"]),
    )
    .unwrap();
    let outcome = rig.starter().run(&request);
    assert_eq!(
        (outcome.exit, outcome.lines),
        (Exit::Usage, vec!["frontend-unknown".to_owned()])
    );
    assert_eq!((rig.starts(), Recording::count(&rig.engine.opens)), (0, 0));
}

/// B-6: a window that ends with a failure, or against the contract, gives the exit of that end.
#[test]
fn b6_the_exit_follows_the_window_exit() {
    assert_eq!(Exit::of_window(WindowExit::Ok), Exit::Ok);
    assert_eq!(Exit::of_window(WindowExit::Failed), Exit::Failed);
    assert_eq!(Exit::of_window(WindowExit::Usage), Exit::Usage);
    assert_eq!(Exit::of_window(WindowExit::Contract), Exit::Contract);
}
