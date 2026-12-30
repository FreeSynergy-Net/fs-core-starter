//! Group `demo-`: the first visible demo. One scripted run of the demo window writes numbered PNG files to `$CARGO_TARGET_DIR/demo/`:
//! the window at start, the menu open, the menu closed by Escape, the first task started (status line "started: ..."), the language changed
//! (the clock text in German, the instant stays). The tasks are SAMPLE DATA of the fake module link; the sink is the `DemoSink`.
//!
//! Pattern: Table of rows - one function per row, one scripted run behind them.

use std::path::PathBuf;

use fs_compositor::windows::InputOutcome;
use fs_core_value::Reference;

use crate::runner::demo_window::DemoWindow;
use crate::runner::demo_window_text::{FIRST_STATUS, SAMPLE_TASKS};
use crate::runner::rows::{Row, Verdict, green, red};

/// The rows of the group.
pub const ROWS: [Row; 3] = [
    Row {
        id: "demo-list-four-tasks",
        check: |_| verdict(list_four_tasks()),
    },
    Row {
        id: "demo-item-press-hands-off",
        check: |_| verdict(item_press_hands_off()),
    },
    Row {
        id: "demo-frames-differ",
        check: |_| verdict(frames_differ()),
    },
];

fn verdict(result: Result<&'static str, String>) -> Verdict {
    match result {
        Ok(why) => green(why),
        Err(why) => red(why),
    }
}

fn first_title() -> &'static str {
    SAMPLE_TASKS[0].1
}

/// The list draws the four sample tasks and the status line says that they are sample data.
fn list_four_tasks() -> Result<&'static str, String> {
    let window = DemoWindow::open()?;
    let texts = window.texts();
    for (_, title) in SAMPLE_TASKS {
        if !texts.iter().any(|t| t == title) {
            return Err(format!("the task {title:?} is not in the scene: {texts:?}"));
        }
    }
    if !texts.iter().any(|t| t == FIRST_STATUS) {
        return Err(format!(
            "the status line has no sample-data notice: {texts:?}"
        ));
    }
    Ok("the list draws the four sample tasks, the status line says they are SAMPLE DATA")
}

/// A press on the first task hands exactly one request with the record to the sink, and the next picture shows "started: <title>".
fn item_press_hands_off() -> Result<&'static str, String> {
    let window = DemoWindow::open()?;
    let before = window.picture();
    match window.press(first_title())? {
        InputOutcome::HandedOff(request) if request.word().as_str() == "tasks.start" => {}
        other => return Err(format!("a hand-off of tasks.start was expected: {other:?}")),
    }
    let handed = window.handed();
    if handed.len() != 1
        || handed[0].record.as_ref().map(Reference::as_str) != Some(SAMPLE_TASKS[0].0)
    {
        return Err(format!(
            "the sink got {handed:?}, wanted one request with the first record"
        ));
    }
    let wanted = format!("started: {}", first_title());
    if !window.texts().contains(&wanted) {
        return Err(format!(
            "no {wanted:?} in the next scene: {:?}",
            window.texts()
        ));
    }
    if window.picture() == before {
        return Err("the picture did not change after the press".to_owned());
    }
    Ok(
        "a press on the first task hands one ActionRequest with its record to the sink; the next frame shows the started text",
    )
}

/// The frame folder: `$CARGO_TARGET_DIR/demo`.
fn folder() -> Result<PathBuf, String> {
    let target = std::env::var_os("CARGO_TARGET_DIR").ok_or("CARGO_TARGET_DIR is not set")?;
    let folder = PathBuf::from(target).join("demo");
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(folder)
}

/// The script: five frames written as PNG files, then the differences checked.
fn frames_differ() -> Result<&'static str, String> {
    let window = DemoWindow::open()?;
    let folder = folder()?;
    let mut frames: Vec<(&str, Vec<u8>)> = vec![("01-start", window.picture())];
    let boxes_start = window.boxes();
    window.press("File")?;
    frames.push(("02-menu-open", window.picture()));
    window.key("escape")?;
    frames.push(("03-menu-closed", window.picture()));
    window.press(first_title())?;
    frames.push(("04-task-started", window.picture()));
    let boxes_started = window.boxes();
    let english = window.texts();
    window.change_language("de")?;
    frames.push(("05-language-german", window.picture()));
    let german = window.texts();
    for (name, text) in [
        ("boxes-01-start", &boxes_start),
        ("boxes-04-task-started", &boxes_started),
    ] {
        let file = folder.join(format!("{name}.txt"));
        std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    for (name, bytes) in &frames {
        if bytes.is_empty() {
            return Err(format!("frame {name} is empty"));
        }
        let file = folder.join(format!("{name}.png"));
        std::fs::write(&file, bytes).map_err(|e| format!("{}: {e}", file.display()))?;
        if !std::fs::metadata(&file).is_ok_and(|m| m.len() > 0) {
            return Err(format!("{} does not exist or is empty", file.display()));
        }
    }
    let differs = |a: usize, b: usize| frames[a].1 != frames[b].1;
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 4)] {
        if !differs(a, b) {
            return Err(format!(
                "frames {} and {} are equal in bytes",
                frames[a].0, frames[b].0
            ));
        }
    }
    if differs(0, 2) {
        return Err("Escape did not give the start frame back".to_owned());
    }
    let (clock_en, clock_de) = ("It is 12:30 on Monday", "Es ist 12:30 Uhr am Montag");
    if !english.iter().any(|t| t == clock_en) || !german.iter().any(|t| t == clock_de) {
        return Err(format!(
            "clock text: english {english:?}, german {german:?}"
        ));
    }
    if !german.iter().any(|t| t.starts_with("started: ")) {
        return Err("the status line lost its text on the language change".to_owned());
    }
    Ok(
        "five PNG frames written to $CARGO_TARGET_DIR/demo, the neighbouring steps differ in bytes, Escape restores the start frame, the clock changes language and keeps the instant",
    )
}
