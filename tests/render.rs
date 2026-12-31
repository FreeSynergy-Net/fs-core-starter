//! Case 1: render a program. The package is found, its program file read, the modules of the file started by the module host and ONE
//! frontend started, the start frontend of the file; the exit is the exit of the frontend.
//!
//! Pattern: Conformance rows - one test per rule; the module services, the frontends and the door are fakes.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;

use std::sync::Arc;

use fs_core_command::CommandAnswer;
use fs_core_starter::FrontendExit;
use fs_core_starter::{Exit, Outcome, Request};
use support::ports::Run;
use support::{Start, World, arguments, record, world};

fn idle() -> CommandAnswer {
    CommandAnswer::Record(record())
}

/// Runs the start `called` + `words` in a thread, ends the frontend the fake shows (the person closes it), quits the program, and gives
/// the outcome and the frontend that was started.
fn started(rig: &World, called: &str, words: &[&str]) -> (Outcome, Arc<Run>) {
    let request = Request::parse(OsStr::new(called), &arguments(words)).unwrap();
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let running = scope.spawn(|| starter.run(&request));
        let run = rig.windows(1).remove(0);
        *run.exit.lock().unwrap() = Some(FrontendExit::Ok);
        // a closed frontend only detaches: the program is quit as its own word
        if let Some(program) = request.program() {
            rig.quit(&program.to_string());
        }
        (running.join().unwrap(), run)
    })
}

fn is(run: &Run, program: &str, frontend: &str) -> bool {
    run.program.to_string() == program && run.frontend.as_str() == frontend
}

/// B-1: `tasks` starts ONE frontend, the start frontend of the program file; the exit is `Ok`.
#[test]
fn b1_a_program_name_starts_one_frontend_with_the_start_frontend() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let (outcome, run) = started(&rig, "fs-core-starter", &["tasks"]);
    assert_eq!(outcome, Outcome::done());
    assert_eq!(rig.frontends.started(), 1);
    assert!(is(&run, "tasks", "board"));
}

/// B-1b: the engine of the record's frontend goes to the start of the frontend; a record that names none gives `None` (the one engine of today).
#[test]
fn b1b_the_engine_of_the_record_reaches_the_frontend_start() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let (outcome, _) = started(&rig, "fs-core-starter", &["tasks"]);
    assert_eq!(outcome, Outcome::done());
    assert_eq!(*rig.frontends.engines.lock().unwrap(), vec![None]);
    let named = world(Start::Listens, idle());
    named.tasks();
    *named.installed.engine.lock().unwrap() = Some("fs-engine-blinc-window".to_owned());
    let (outcome, _) = started(&named, "fs-core-starter", &["tasks"]);
    assert_eq!(outcome, Outcome::done());
    assert_eq!(
        *named.frontends.engines.lock().unwrap(),
        vec![Some("fs-engine-blinc-window".to_owned())]
    );
}

/// B-2: the call name `fs-tasks` is the same as the bare word `tasks`.
#[test]
fn b2_the_call_name_is_the_program() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let (outcome, run) = started(&rig, "/usr/bin/fs-tasks", &[]);
    assert_eq!(outcome.exit, Exit::Ok);
    assert!(is(&run, "tasks", "board"));
    assert_eq!(rig.frontends.started(), 1);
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

/// B-4: an explicit `?frontend=` starts that frontend; the start frontend of the file is not used.
#[test]
fn b4_an_explicit_frontend_wins() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    let (outcome, run) = started(&rig, "fs-core-starter", &["fs:program/tasks?frontend=list"]);
    assert_eq!(outcome.exit, Exit::Ok);
    assert!(is(&run, "tasks", "list"));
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
    assert_eq!((rig.starts(), rig.frontends.started()), (0, 0));
}

/// B-6: a frontend that ends with a failure, or against the contract, gives the exit of that end.
#[test]
fn b6_the_exit_follows_the_frontend_exit() {
    assert_eq!(Exit::of_frontend(FrontendExit::Ok), Exit::Ok);
    assert_eq!(Exit::of_frontend(FrontendExit::Failed), Exit::Failed);
    assert_eq!(Exit::of_frontend(FrontendExit::Usage), Exit::Usage);
    assert_eq!(Exit::of_frontend(FrontendExit::Contract), Exit::Contract);
}

/// B-7: a frontend that cannot be started is a failure of this start with its word, and the program is not left running.
#[test]
fn b7_a_refused_frontend_start_is_a_failure_with_its_word() {
    let rig = world(Start::Listens, idle());
    rig.tasks();
    *rig.frontends.refuse.lock().unwrap() = Some("not-wired");
    let request = Request::parse(OsStr::new("fs-core-starter"), &arguments(&["tasks"])).unwrap();
    let outcome = rig.starter().run(&request);
    assert_eq!(
        (outcome.exit, outcome.lines),
        (Exit::Failed, vec!["frontend-refused: not-wired".to_owned()])
    );
}

/// B-8: the door names nobody: no frontend starts, the exit is `Forbidden` with the word `no-actor` (a gate before the start, fail closed).
#[test]
fn b8_no_person_means_no_frontend() {
    let mut rig = world(Start::Listens, idle());
    rig.tasks();
    rig.door.names_actor = false;
    let request = Request::parse(OsStr::new("fs-core-starter"), &arguments(&["tasks"])).unwrap();
    let outcome = rig.starter().run(&request);
    assert_eq!(
        (outcome.exit, outcome.lines),
        (Exit::Forbidden, vec!["no-actor".to_owned()])
    );
    assert_eq!(rig.frontends.started(), 0);
    assert_eq!(rig.starts(), 0, "no module starts without a person");
}
