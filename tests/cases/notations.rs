//! The rows of the other notations: the same command in a command line, a program file, markdown and html gives the same canonical bytes,
//! and the markdown link read by the format goes through the starter's act flow.
//!
//! Pattern: Table of rows (helpers of `rows.rs`) - each function gives one verdict.

use std::ffi::OsStr;

use fs_core_command::{Command, CommandAnswer, Mode, encode};
use fs_core_format_html::elements;
use fs_core_format_markdown::commands;
use fs_core_starter::{Exit, Request};

use crate::runner::rows::Verdict;
use crate::runner::support::{Start, arguments, record, world};

/// The four target kinds a notation can express, each as its text and the mode a link or image of it has.
const KINDS: [(&str, &str, Mode); 4] = [
    ("word act", "fs:tasks.new-task?title=x", Mode::Act),
    ("program render", "fs:program/tasks", Mode::Render),
    (
        "object render",
        "fs:object/task/0193f5c2-0000-7000-8000-000000000001",
        Mode::Render,
    ),
    ("workflow act", "fs:workflow/nightly?day=mon", Mode::Act),
];

fn line_bytes(text: &str, mode: Mode) -> Vec<u8> {
    let flag = if mode == Mode::Act {
        "--act"
    } else {
        "--render"
    };
    let request = Request::parse(OsStr::new("fs-core-starter"), &arguments(&[flag, text])).unwrap();
    encode(request.command()).unwrap()
}

fn markdown_command(text: &str, mode: Mode) -> Result<Command, String> {
    let bang = if mode == Mode::Render { "!" } else { "" };
    let found =
        commands(&format!("Before {bang}[label]({text}) after.")).map_err(|e| format!("{e:?}"))?;
    let [item] = found.as_slice() else {
        return Err(format!("{} items, one expected", found.len()));
    };
    item.command.clone().map_err(|e| e.refusal().code.as_text())
}

fn html_command(text: &str, mode: Mode) -> Result<Command, String> {
    let word = if mode == Mode::Act { "act" } else { "render" };
    let page = format!("<p><fs-object target=\"{text}\" mode=\"{word}\">label</fs-object></p>");
    let found = elements(&page).map_err(|e| format!("{e:?}"))?;
    let [item] = found.as_slice() else {
        return Err(format!("{} items, one expected", found.len()));
    };
    item.command.clone().map_err(|e| e.refusal().code.as_text())
}

fn same_bytes(notation: &str, read: fn(&str, Mode) -> Result<Command, String>) -> Verdict {
    for (kind, text, mode) in KINDS {
        let expected = line_bytes(text, mode);
        match read(text, mode).map(|command| encode(&command).unwrap()) {
            Ok(bytes) if bytes == expected => {}
            Ok(_) => return Verdict::Red(format!("{notation}: other bytes for {kind}")),
            Err(why) => return Verdict::Red(format!("{notation}: {kind} refused: {why}")),
        }
    }
    let refused = read("fs:Tasks.bad", Mode::Act).err().unwrap_or_default();
    if !refused.ends_with("-syntax") || !refused.starts_with(notation) {
        return Verdict::Red(format!("{notation}: bad syntax gave `{refused}`"));
    }
    Verdict::Green(format!(
        "{notation} and the command line give the same fs-command/1 bytes for word act, program render, object render and workflow act; bad syntax is `{refused}`. Checkable here: syntax only. An unknown word is the word registry's and a forbidden word the door's: both are fakes in this build, so not checked"
    ))
}

pub fn markdown() -> Verdict {
    same_bytes("markdown", markdown_command)
}

pub fn html() -> Verdict {
    same_bytes("html", html_command)
}

/// A markdown text with a link: the format reads the act item, the starter runs it against the fake workflow port, and the port gets
/// the bytes of the same command line.
pub fn act_markdown() -> Verdict {
    let text = "# Notes\n\nPlease [add a task](fs:tasks.new-task?title=x) today.\n";
    let found = match commands(text) {
        Ok(found) => found,
        Err(why) => return Verdict::Red(format!("markdown refused the text: {why:?}")),
    };
    let Some(Ok(command)) = found.into_iter().map(|item| item.command).find(|command| {
        command
            .as_ref()
            .is_ok_and(|command| command.mode() == Mode::Act)
    }) else {
        return Verdict::Red("no act item in the text".to_owned());
    };
    let rig = world(Start::Listens, CommandAnswer::Record(record()));
    let outcome = rig.starter().run(&Request::from_command(command));
    if outcome.exit != Exit::Ok {
        return Verdict::Red(format!("the act ended with {:?}", outcome.exit));
    }
    let sent = rig.acts.seen.lock().unwrap().clone();
    if sent != vec![line_bytes("fs:tasks.new-task?title=x", Mode::Act)] {
        return Verdict::Red("the port did not get the bytes of the command line".to_owned());
    }
    if rig.window_count() != 0 || rig.starts() != 0 {
        return Verdict::Red("the act opened a window or started a module".to_owned());
    }
    Verdict::Green(
        "markdown link read by the format, run through the act flow: the fake workflow port got the bytes of the command line; the real workflow host and door are still fakes".to_owned(),
    )
}
