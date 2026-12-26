//! Group `clock-`: the clock window. One real row (the clock's program file in the dev install becomes a Render command with the same
//! bytes as the call name); every other part is a red row that names what is missing.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use std::ffi::OsStr;

use fs_core_command::encode;
use fs_core_starter::Request;
use fs_format_fsp::parse_program as parse;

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
        check: |_| not_wired("compositor and engine behind the starter: the window of the clock"),
    },
    Row {
        id: "clock-live-time",
        check: |_| not_wired("live view of the clock object reaching the window"),
    },
    Row {
        id: "clock-language",
        check: |_| not_wired("language object: a language change shown in the clock window"),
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
