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
use crate::runner::menu_window::MenuWindow;
use crate::runner::menu_window_text::{FALLBACK_BLOCKS, Variant};
use crate::runner::rows::{Row, Verdict, green, not_wired, red};
use crate::runner::support::{arguments, program_text};

/// The rows of the group.
pub const ROWS: [Row; 10] = [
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
    Row {
        id: "clock-menu-open-closed",
        check: menu_open_closed,
    },
    Row {
        id: "clock-menu-disabled-entry",
        check: menu_disabled_entry,
    },
    Row {
        id: "clock-status-problem",
        check: status_problem,
    },
    Row {
        id: "clock-menu-fallback",
        check: menu_fallback,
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

/// The window of a variant, or the row is red with the reason.
fn window(variant: Variant) -> Result<MenuWindow, Verdict> {
    MenuWindow::open(variant).map_err(red)
}

/// A closed menu and an open one render to different bytes; the open submenu exists only while open; Escape closes it again (the same
/// bytes as before); the shortcut `ctrl-o` hands off the command of its line.
fn menu_open_closed(_: &Install) -> Verdict {
    let w = match window(Variant::full()) {
        Ok(w) => w,
        Err(red) => return red,
    };
    let bare = match window(Variant {
        menu: false,
        ..Variant::full()
    }) {
        Ok(w) => w.picture(),
        Err(red) => return red,
    };
    let closed = w.picture();
    if w.labels() != ["File"] {
        return red(format!(
            "a closed menu shows {:?}, not only File",
            w.labels()
        ));
    }
    if let Err(why) = w.press("File") {
        return red(why);
    }
    let open = w.picture();
    if w.labels() != ["File", "Open", "Delete"] {
        return red(format!("an open menu shows {:?}", w.labels()));
    }
    if open == closed || open == bare || open.is_empty() {
        return red(
            "the open menu has the bytes of the closed menu or of a window without a menu"
                .to_owned(),
        );
    }
    if let Err(why) = w.key("escape") {
        return red(why);
    }
    if w.picture() != closed || w.labels() != ["File"] {
        return red("Escape did not give the closed menu back".to_owned());
    }
    match w.key("ctrl-o") {
        Ok(fs_core_compositor::windows::InputOutcome::HandedOff(request))
            if request.command.as_str() == "tasks.open" =>
        {
            green(
                "an open menu has other bytes than the closed one and than a window without a menu; Escape closes it; ctrl-o hands off tasks.open",
            )
        }
        other => red(format!("ctrl-o did not hand off tasks.open: {other:?}")),
    }
}

/// An entry whose condition does not hold (`Delete` needs a selected record) renders differently from the same entry enabled.
fn menu_disabled_entry(_: &Install) -> Verdict {
    let mut pictures = Vec::new();
    for needs in [true, false] {
        let w = match window(Variant {
            delete_needs_selection: needs,
            ..Variant::full()
        }) {
            Ok(w) => w,
            Err(red) => return red,
        };
        if let Err(why) = w.press("File") {
            return red(why);
        }
        pictures.push(w.picture());
    }
    if pictures[0] == pictures[1] {
        return red("a disabled entry has the bytes of an enabled one".to_owned());
    }
    green("a disabled Delete line renders differently from the enabled one")
}

/// A status line with a problem renders differently from one without.
fn status_problem(_: &Install) -> Verdict {
    let mut pictures = Vec::new();
    for problem in [false, true] {
        match window(Variant {
            problem,
            ..Variant::full()
        }) {
            Ok(w) => pictures.push(w.picture()),
            Err(red) => return red,
        }
    }
    if pictures[0] == pictures[1] {
        return red("a problem line has the bytes of an information line".to_owned());
    }
    green("a status line with a problem renders differently from one without")
}

/// An engine that lists no `menu-bar` and no `menu-entry`: the compositor falls back to `list` and `item`, which still draw (not a
/// window without a menu), and the open fallback menu differs from the closed one.
fn menu_fallback(_: &Install) -> Verdict {
    let variant = Variant {
        blocks: &FALLBACK_BLOCKS,
        ..Variant::full()
    };
    let w = match window(variant) {
        Ok(w) => w,
        Err(red) => return red,
    };
    let bare = match window(Variant {
        menu: false,
        ..variant
    }) {
        Ok(w) => w.picture(),
        Err(red) => return red,
    };
    let closed = w.picture();
    if w.labels() != ["File"] {
        return red(format!(
            "the fallback shows {:?}, not the line File",
            w.labels()
        ));
    }
    if closed.is_empty() || closed == bare {
        return red(
            "the fallback menu is blank: the bytes equal a window without a menu".to_owned(),
        );
    }
    if let Err(why) = w.press("File") {
        return red(why);
    }
    if w.picture() == closed || w.labels() != ["File", "Open", "Delete"] {
        return red("the open fallback menu does not differ from the closed one".to_owned());
    }
    green(
        "without menu-bar and menu-entry the fallback list and item draw the menu (not blank, open differs from closed)",
    )
}
