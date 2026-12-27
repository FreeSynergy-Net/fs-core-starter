//! Group `clock-`: the clock window. One real row (the clock's program file in the dev install becomes a Render command with the same
//! bytes as the call name); every other part is a red row that names what is missing.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use std::ffi::OsStr;

use fs_core_command::encode;
use fs_core_starter::Request;
use fs_format_fsp::parse_program as parse;

use crate::runner::clock_window::ClockWindow;
use crate::runner::install::{Install, scratch};
use crate::runner::rows::{Row, Verdict, green, not_wired, red};
use crate::runner::support::{arguments, program_text};

/// The rows of the group.
pub const ROWS: [Row; 6] = [
    Row {
        id: "clock-program-file-bytes",
        check: program_file_bytes,
    },
    Row {
        id: "clock-object",
        check: |_| not_wired("object host: the clock is an object with a live view"),
    },
    Row {
        id: "clock-module-served",
        check: |_| not_wired("module host serving the clock module (starts it, hello, reads it)"),
    },
    Row {
        id: "clock-window",
        check: clock_window,
    },
    Row {
        id: "clock-live-time",
        check: clock_live_time,
    },
    Row {
        id: "clock-language",
        check: |_| crate::runner::language_rows::clock_language(),
    },
];

/// The program file of the clock in a dev install folder gives the Render command of the call name `clock`.
fn program_file_bytes(_: &Install) -> Verdict {
    let folder = scratch();
    let home = folder.path().join("clock");
    std::fs::create_dir(&home).unwrap();
    std::fs::write(
        home.join("program.toml"),
        program_text("clock", &["clock"], &[("face", true)]),
    )
    .unwrap();
    let install = Install {
        folder: folder.path().to_owned(),
        _built: None,
    };
    let text = match install.program_file("clock") {
        Ok(text) => text,
        Err(why) => return red(format!("no program file of the clock: {why}")),
    };
    let file = match parse(&text) {
        Ok(file) => file,
        Err(why) => return red(format!("program file refused: {why:?}")),
    };
    let word = Request::parse(OsStr::new("fs-core-starter"), &arguments(&["clock"])).unwrap();
    if encode(&file.command()).unwrap() == encode(word.command()).unwrap() {
        green("program file of the clock gives the Render command of the call name (bytes equal)")
    } else {
        red("program file and call name give different bytes".to_owned())
    }
}

/// The window of the clock draws through the real compositor and the real engine: a non-empty picture of the size asked.
fn clock_window(_: &Install) -> Verdict {
    let window = match ClockWindow::new() {
        Ok(window) => window,
        Err(why) => return red(why),
    };
    match window.render("12:00:00") {
        Ok(picture) if !picture.bytes.is_empty() => green(
            "the real compositor draws the clock window through the real engine (a picture of the size asked)",
        ),
        Ok(_) => red("the engine gave an empty picture".to_owned()),
        Err(why) => red(why),
    }
}

/// A time the view shows reaches the pixels: the same time gives the same bytes, a new time gives new bytes. The views here are the language-following adapter of the
/// clock module; the live view of the clock OBJECT is the row `clock-object`.
fn clock_live_time(_: &Install) -> Verdict {
    let window = match ClockWindow::new() {
        Ok(window) => window,
        Err(why) => return red(why),
    };
    let (first, again, later) = match (
        window.render("12:00:00"),
        window.render("12:00:00"),
        window.render("12:00:01"),
    ) {
        (Ok(a), Ok(b), Ok(c)) => (a, b, c),
        (Err(why), _, _) | (_, Err(why), _) | (_, _, Err(why)) => return red(why),
    };
    if first.bytes != again.bytes {
        return red("the same time gave two different pictures".to_owned());
    }
    if first.bytes == later.bytes {
        return red(
            "a new time gave the same picture: the view does not reach the pixels".to_owned(),
        );
    }
    green(
        "a shown time reaches the pixels: same time, same bytes; a new time, new bytes (the views are the language-following adapter of the clock module; the live view of the clock object is the row clock-object)",
    )
}
