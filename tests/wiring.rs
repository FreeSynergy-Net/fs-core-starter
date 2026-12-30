//! The parts the binary does not have yet, and the clock it reads once.
//!
//! Pattern: Conformance rows - one test per rule.

#![cfg(unix)]

mod support;

use fs_connection_local::Signed;
use fs_core_command::{CommandAnswer, RefusalCode};
use fs_core_starter::unwired::{NOT_WIRED, NoWorkflowHost};
use fs_core_starter::{ActPort as _, Exit};
use support::{Start, arguments, record, world};

/// W-1: the workflow host that is not connected answers `not-wired`, and that is a failure (exit 1), not a refusal by the door (exit 4).
#[test]
fn w1_not_wired_is_a_failure_not_a_door_refusal() {
    let request = fs_core_starter::Request::parse(
        std::ffi::OsStr::new("x"),
        &arguments(&["fs:tasks.new-task"]),
    )
    .unwrap();
    let signed = Signed {
        bytes: vec![1],
        signature: [0; 64],
    };
    let CommandAnswer::Refused(refusal) = NoWorkflowHost.act(request.command(), &signed) else {
        panic!("not wired must refuse");
    };
    assert_eq!(refusal.code.as_text(), NOT_WIRED);
    assert_eq!(Exit::of_refusal(&refusal.code), Exit::Failed);
    let denied = RefusalCode::Door(fs_core_command::CodeWord::parse("door-denied").unwrap());
    assert_eq!(Exit::of_refusal(&denied), Exit::Forbidden);
}

/// W-2: the installed list is opened with the reading of the clock it was given (not with zero).
#[test]
fn w2_the_list_is_opened_with_the_clock_reading() {
    let rig = world(Start::Listens, CommandAnswer::Record(record()));
    rig.tasks();
    let host = rig.starter();
    drop(host);
    let installed =
        fs_core_starter::open_installed(&rig.install, &support::FixedClock(4321)).unwrap();
    let times: Vec<Option<u64>> = installed.log().map(|entry| entry.at_ms).collect();
    assert_eq!(times.len(), 1);
    assert!(times.iter().all(|at| *at == Some(4321)), "{times:?}");
}

/// W-3: the real clock reads real time: it is not zero and it does not go back.
#[test]
fn w3_the_monotonic_clock_moves_forward() {
    use fs_core_starter::{Clock as _, MonotonicClock};
    let first = MonotonicClock.now_ms();
    assert!(first > 0);
    assert!(MonotonicClock.now_ms() >= first);
}
