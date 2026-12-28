//! Group `inst-`: the installer by command, no window. The first steps (the command line becomes ONE command with the word, the bytes
//! equal in every notation, no window, no module started) run today; every part behind them is a red row that names what is missing.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use std::ffi::OsStr;

use fs_core_command::{CommandAnswer, Param, Target, encode};
use fs_core_starter::{Exit, Request};

use crate::runner::install::Install;
use crate::runner::rows::{Row, Verdict, green, not_wired, red};
use crate::runner::support::{Start, arguments, record, world};

const LINE: &str = "fs:package.install?offer=clock";

/// The rows of the group, in the order of the installer path.
pub const ROWS: [Row; 9] = [
    Row {
        id: "inst-one-command",
        check: one_command,
    },
    Row {
        id: "inst-same-bytes",
        check: same_bytes,
    },
    Row {
        id: "inst-no-window",
        check: no_window,
    },
    Row {
        id: "inst-door-stamp",
        check: |_| not_wired("door: the stamp of the person on the install command"),
    },
    Row {
        id: "inst-package-service",
        check: |_| {
            not_wired(
                "package service as a module of the module host (it is a service of the old kernel)",
            )
        },
    },
    Row {
        id: "inst-catalog-offer",
        check: |_| not_wired("catalog service: the offer of the clock read module to module"),
    },
    Row {
        id: "inst-elevated-run",
        check: |_| not_wired("elevated run without a window: an install helper on the terminal"),
    },
    Row {
        id: "inst-installed-record",
        check: |_| not_wired("object host: the installed record is written there"),
    },
    Row {
        id: "inst-programs-push",
        check: |_| {
            not_wired(
                "workflow host: the programs of the checked package pushed, `for` only on the package host's stamp",
            )
        },
    },
];

fn request(words: &[&str]) -> Request {
    Request::parse(OsStr::new("fs-core-starter"), &arguments(words)).unwrap()
}

/// The command line `package.install offer=clock` is ONE command: the word of the package module, the param `offer`.
fn one_command(_: &Install) -> Verdict {
    let command = request(&[LINE]).command().clone();
    let Target::Word { module, word } = command.target() else {
        return red("the command line did not become a word".to_owned());
    };
    // A list parameter is no text: it is named `<list>` so the comparison below is red, never skipped.
    let params: Vec<(String, &str)> = command
        .params()
        .iter()
        .map(|(name, value)| {
            let text = match value {
                Param::Text(text) => text.as_str(),
                Param::List(_) => "<list>",
            };
            (name.to_string(), text)
        })
        .collect();
    if module.to_string() == "package"
        && word.to_string() == "install"
        && params == [("offer".to_owned(), "clock")]
    {
        green("one Command: word package.install, param offer=clock")
    } else {
        red(format!("unexpected command {}", command.target_text()))
    }
}

/// The explicit `--act` form of the same line gives the same bytes as the default (a word is an act).
fn same_bytes(_: &Install) -> Verdict {
    let plain = encode(request(&[LINE]).command()).unwrap();
    let flagged = encode(request(&["--act", LINE]).command()).unwrap();
    if plain == flagged {
        green("the line and the line with --act give the same canonical bytes")
    } else {
        red("the notations give different bytes".to_owned())
    }
}

/// Typed as a command: the canonical bytes go to the workflow port, no window opens, no module starts (fakes only).
fn no_window(_: &Install) -> Verdict {
    let rig = world(Start::Listens, CommandAnswer::Record(record()));
    let request = request(&[LINE]);
    let outcome = rig.starter().run(&request);
    if outcome.exit != Exit::Ok {
        return red(format!("the act ended with {:?}", outcome.exit));
    }
    let sent = rig.acts.seen.lock().unwrap().clone();
    if sent != vec![encode(request.command()).unwrap()] {
        return red("the fake port did not get the canonical bytes".to_owned());
    }
    if rig.window_count() != 0 || rig.starts() != 0 {
        return red("the install opened a window or started a module".to_owned());
    }
    green("canonical bytes sent, no window, no module started (fake port only)")
}
