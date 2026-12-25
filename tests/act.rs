//! Case 2: act without graphics. An `fs:` word goes to the workflow host as canonical bytes, the answer is written through the format,
//! and no compositor is touched.
//!
//! Pattern: Conformance rows - one test per rule; the compositor and the workflow host are fakes.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;

use fs_core_contract::command::{
    CommandAnswer, DoorCode, Refusal, RefusalCode, WindowState, encode,
};
use fs_core_starter::{Exit, Request};
use support::ports::Recording;
use support::{Start, arguments, world};

fn request(words: &[&str]) -> Request {
    Request::parse(OsStr::new("fs-core-starter"), &arguments(words)).unwrap()
}

/// A-1: an act is sent to the workflow host as the canonical bytes of the command, and the answer is written as lines.
#[test]
fn a1_an_act_is_sent_as_canonical_bytes_and_answered_in_lines() {
    let rig = world(
        Start::Listens,
        CommandAnswer::WindowState(WindowState::Closed),
    );
    let request = request(&["fs:tasks.new-task?title=x"]);
    let outcome = rig.starter().run(&request);
    assert_eq!(outcome.exit, Exit::Ok);
    assert_eq!(outcome.lines, vec!["window: closed".to_owned()]);
    let seen = rig.acts.seen.lock().unwrap();
    assert_eq!(*seen, vec![encode(request.command()).unwrap()]);
}

/// A-2: an act touches no compositor and starts no module.
#[test]
fn a2_an_act_touches_no_compositor_and_starts_no_module() {
    let rig = world(
        Start::Listens,
        CommandAnswer::WindowState(WindowState::Closed),
    );
    rig.tasks();
    let _ = rig.starter().run(&request(&["fs:tasks.new-task?title=x"]));
    assert_eq!(Recording::count(&rig.engine.opens), 0);
    assert_eq!(Recording::count(&rig.engine.targets), 0);
    assert_eq!(rig.window_count(), 0);
    assert_eq!(rig.starts(), 0);
}

/// A-3: an act without a stamp from the door is refused by the door's code and never reaches the workflow host.
#[test]
fn a3_an_act_without_a_stamp_is_forbidden() {
    let mut rig = world(
        Start::Listens,
        CommandAnswer::WindowState(WindowState::Closed),
    );
    rig.door.act_stamp = false;
    let outcome = rig.starter().run(&request(&["fs:tasks.new-task"]));
    assert_eq!(outcome.exit, Exit::Forbidden);
    assert_eq!(outcome.lines, vec!["refused: no-stamp".to_owned()]);
    assert!(rig.acts.seen.lock().unwrap().is_empty());
}

/// A-4: an act the workflow host answers with a refusal is written with its code and detail, and exits by the owner of the code.
#[test]
fn a4_a_refusal_of_the_workflow_host_is_written_with_its_code() {
    let refused = CommandAnswer::Refused(Refusal {
        code: RefusalCode::Door(DoorCode::parse("door-denied").unwrap()),
        detail: Some("first line\nsecond line".to_owned()),
    });
    let rig = world(Start::Listens, refused);
    let outcome = rig.starter().run(&request(&["fs:tasks.new-task"]));
    assert_eq!(outcome.exit, Exit::Forbidden);
    assert_eq!(
        outcome.lines,
        vec![
            "refused: door-denied".to_owned(),
            "detail: first line second line".to_owned()
        ]
    );
}
