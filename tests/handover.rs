//! What a later start of a running program may ask: the same program in the frontend it runs in, or in none named. A start that asks for
//! ANOTHER frontend would only raise the window and lose its request, so it is refused (`instance-refused`, exit 1).
//!
//! Pattern: Conformance rows - real sockets in a private runtime folder, the compositor is a fake.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;
use std::time::{Duration, Instant};

use fs_core_command::CommandAnswer;
use fs_core_starter::{Exit, Outcome, Request};
use support::ports::Recording;
use support::{Start, arguments, record, world};

fn request(word: &str) -> Request {
    Request::parse(OsStr::new("fs-core-starter"), &arguments(&[word])).unwrap()
}

/// H-1: a second start asking for another frontend is refused and does not raise; the same frontend is taken and raises.
#[test]
fn h1_another_frontend_is_refused_the_same_one_is_taken() {
    let rig = world(Start::Listens, CommandAnswer::Record(record()));
    rig.tasks();
    let starter = rig.starter();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| starter.run(&request("tasks")));
        rig.windows(1);
        let other = starter.run(&request("fs:program/tasks?frontend=list"));
        assert_eq!(other, Outcome::with_line(Exit::Failed, "instance-refused"));
        assert_eq!(Recording::count(&rig.engine.raises), 0);
        assert_eq!(rig.window_count(), 1);
        let same = starter.run(&request("fs:program/tasks?frontend=board"));
        assert_eq!(same, Outcome::done());
        let began = Instant::now();
        while Recording::count(&rig.engine.raises) == 0 {
            assert!(began.elapsed() < Duration::from_secs(2), "not raised");
            std::thread::sleep(Duration::from_millis(2));
        }
        rig.end(1, &["tasks"]);
        assert_eq!(first.join().unwrap().exit, Exit::Ok);
    });
}
