//! The rows of the four cases. Each row is ONE function that gives a verdict; a red row names the part that is not wired yet, in plain
//! words. When a part lands, only the function of its row changes.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use std::ffi::OsStr;
use std::path::Path;

use fs_core_command::{CommandAnswer, encode};
use fs_core_format_program_file::parse;
use fs_core_starter::{Exit, Request};

use crate::install::Install;
use crate::support::tree::FORBIDDEN;
use crate::support::tree::normal_closure;
use crate::support::{Start, arguments, record, world};

/// The size line of the starter, in lines of `src`.
const SIZE_LINE: usize = 2000;

/// What a row found.
pub enum Verdict {
    Green(String),
    Red(String),
}

fn green(reason: &str) -> Verdict {
    Verdict::Green(reason.to_owned())
}

fn red(reason: String) -> Verdict {
    Verdict::Red(reason)
}

fn not_wired(part: &str) -> Verdict {
    red(format!("not wired: {part}"))
}

/// A row: its id and its function.
pub struct Row {
    pub id: &'static str,
    pub check: fn(&Install) -> Verdict,
}

/// All rows, in the order of the page.
pub const ROWS: [Row; 15] = [
    Row {
        id: "case1-window",
        check: case1_window,
    },
    Row {
        id: "case1-new-task",
        check: case1_new_task,
    },
    Row {
        id: "case2-act-fake-port",
        check: case2_act_fake_port,
    },
    Row {
        id: "case2-act-real",
        check: case2_act_real,
    },
    Row {
        id: "case2-act-markdown",
        check: case2_act_markdown,
    },
    Row {
        id: "case3-second-window",
        check: case3_second_window,
    },
    Row {
        id: "case3-reader",
        check: case3_reader,
    },
    Row {
        id: "case3-language",
        check: case3_language,
    },
    Row {
        id: "check4-stamp",
        check: check4_stamp,
    },
    Row {
        id: "check4-no-names",
        check: check4_no_names,
    },
    Row {
        id: "check4-size",
        check: check4_size,
    },
    Row {
        id: "check4-tree",
        check: check4_tree,
    },
    Row {
        id: "case5-command-line-program-file",
        check: case5_same_bytes,
    },
    Row {
        id: "case5-markdown",
        check: case5_markdown,
    },
    Row {
        id: "case5-html",
        check: case5_html,
    },
];

fn case1_window(_: &Install) -> Verdict {
    not_wired(
        "the starter has no door, compositor, engine or object host behind it (only fakes in its own tests)",
    )
}

fn case1_new_task(_: &Install) -> Verdict {
    not_wired("workflow host and object host: \"new task\" ends nowhere yet")
}

/// The act flow against the fake workflow port: canonical bytes out, no window, no module started.
fn case2_act_fake_port(_: &Install) -> Verdict {
    let rig = world(Start::Listens, CommandAnswer::Record(record()));
    rig.tasks();
    let request = Request::parse(
        OsStr::new("fs-core-starter"),
        &arguments(&["fs:tasks.new-task?title=x"]),
    )
    .unwrap();
    let outcome = rig.starter().run(&request);
    if outcome.exit != Exit::Ok {
        return red(format!("the act ended with {:?}", outcome.exit));
    }
    let sent = rig.acts.seen.lock().unwrap().clone();
    if sent != vec![encode(request.command()).unwrap()] {
        return red("the fake workflow port did not get the canonical bytes".to_owned());
    }
    if rig.window_count() != 0 || rig.starts() != 0 {
        return red("the act opened a window or started a module".to_owned());
    }
    green("fake workflow port got the canonical bytes; no window, no module (fakes only)")
}

fn case2_act_real(_: &Install) -> Verdict {
    not_wired("door and workflow host: the act goes to a fake port")
}

fn case2_act_markdown(_: &Install) -> Verdict {
    not_wired("markdown format crate: not in the starter and not in the build aid")
}

fn case3_second_window(_: &Install) -> Verdict {
    not_wired("fs-writers module and a compositor that holds a second window")
}

fn case3_reader(_: &Install) -> Verdict {
    not_wired("the reader library for `![text](target)` and `<fs-object>` inside a text")
}

fn case3_language(_: &Install) -> Verdict {
    not_wired("language object and clock object with a live view")
}

fn check4_stamp(_: &Install) -> Verdict {
    not_wired("door: no real stamp source, only a fake one")
}

fn check4_no_names(_: &Install) -> Verdict {
    not_wired("the scan over the new repos for a program or module name")
}

fn lines_of(folder: &Path) -> usize {
    let mut total = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            total += lines_of(&path);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            total += std::fs::read_to_string(&path).unwrap().lines().count();
        }
    }
    total
}

fn check4_size(_: &Install) -> Verdict {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let lines = lines_of(&src);
    if lines < SIZE_LINE {
        green(&format!("{lines} lines of src, line is {SIZE_LINE}"))
    } else {
        red(format!(
            "{lines} lines of src, over the line of {SIZE_LINE}"
        ))
    }
}

fn check4_tree(_: &Install) -> Verdict {
    let closure = normal_closure();
    if closure.len() <= 10 {
        return red("the lock was not read".to_owned());
    }
    let found: Vec<&String> = closure
        .iter()
        .filter(|name| FORBIDDEN.iter().any(|word| name.contains(word)))
        .collect();
    if found.is_empty() {
        green(&format!(
            "{} crates in the closure, no drawing crate",
            closure.len()
        ))
    } else {
        red(format!("drawing crates in the tree: {found:?}"))
    }
}

fn bytes(words: &[&str]) -> Vec<u8> {
    let request = Request::parse(OsStr::new("fs-core-starter"), &arguments(words)).unwrap();
    encode(request.command()).unwrap()
}

/// The command line, the call name and the text form against the program file of the dev install.
fn case5_same_bytes(install: &Install) -> Verdict {
    let text = match install.program_file("tasks") {
        Ok(text) => text,
        Err(why) => return red(format!("no program file of tasks: {why}")),
    };
    let file = match parse(&text) {
        Ok(file) => file,
        Err(why) => return red(format!("program file refused: {why:?}")),
    };
    let by_file = encode(&file.command()).unwrap();
    let by_word = bytes(&["tasks"]);
    let by_text = bytes(&["fs:program/tasks"]);
    if by_word == by_text && by_file == by_text {
        green("command line, text form and program file give the same bytes")
    } else {
        red("the notations give different bytes".to_owned())
    }
}

fn case5_markdown(_: &Install) -> Verdict {
    not_wired("markdown format crate: not in the starter and not in the build aid")
}

fn case5_html(_: &Install) -> Verdict {
    not_wired("html format crate: not in the starter and not in the build aid")
}
