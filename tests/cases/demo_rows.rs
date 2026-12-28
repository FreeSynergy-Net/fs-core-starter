//! Group `demo-`: the tasks window on the real path (the compositor of the display kit over the description of fs-tasks T1, the real engine
//! with the drawers of the workbench, the detail page, the notice and the checklist). The rows check the scene (the four sample tasks, the
//! detail of the first task with its fields) and write numbered PNG files to `$CARGO_TARGET_DIR/demo/`: the window at start, the second task
//! chosen. The tasks are SAMPLE DATA of the fake module link.
//!
//! Pattern: Table of rows - one function per row, one scripted run behind them.

use std::path::PathBuf;

use crate::runner::demo_window::DemoWindow;
use crate::runner::demo_window_text::SAMPLE_TASKS;
use crate::runner::rows::{Row, Verdict, green, red};

/// The rows of the group.
pub const ROWS: [Row; 3] = [
    Row {
        id: "demo-tasks-list-four",
        check: |_| verdict(list_four()),
    },
    Row {
        id: "demo-tasks-detail-first",
        check: |_| verdict(detail_first()),
    },
    Row {
        id: "demo-tasks-frames",
        check: |_| verdict(frames()),
    },
];

fn verdict(result: Result<&'static str, String>) -> Verdict {
    match result {
        Ok(why) => green(why),
        Err(why) => red(why),
    }
}

/// The side list draws the four sample tasks.
fn list_four() -> Result<&'static str, String> {
    let window = DemoWindow::open()?;
    let texts = window.texts();
    for (_, title) in SAMPLE_TASKS {
        if !texts.iter().any(|t| t == title) {
            return Err(format!(
                "the task {title:?} is not in the scene: {texts:?}\n{}",
                window.boxes()
            ));
        }
    }
    Ok("the side list draws the four sample tasks")
}

/// The detail page shows the first task: its description as the summary, its state and its fields.
fn detail_first() -> Result<&'static str, String> {
    let window = DemoWindow::open()?;
    let texts = window.texts();
    for wanted in [
        "The quarterly report for the board",
        "2026-12-31",
        "work, board",
    ] {
        if !texts.iter().any(|t| t == wanted) {
            return Err(format!("{wanted:?} is not in the scene: {texts:?}"));
        }
    }
    let boxes = window.boxes();
    for block in ["workbench", "list", "detail-page"] {
        if !boxes.contains(block) {
            return Err(format!("no {block} node in the scene:\n{boxes}"));
        }
    }
    Ok("the detail page shows the first task with its fields, inside a workbench beside the list")
}

/// The frame folder: `$CARGO_TARGET_DIR/demo`.
fn folder() -> Result<PathBuf, String> {
    let target = std::env::var_os("CARGO_TARGET_DIR").ok_or("CARGO_TARGET_DIR is not set")?;
    let folder = PathBuf::from(target).join("demo");
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(folder)
}

/// The script: the start frame and the frame after the second task is chosen, written as PNG files with the boxes, and the two differ.
fn frames() -> Result<&'static str, String> {
    let window = DemoWindow::open()?;
    let folder = folder()?;
    let mut frames: Vec<(&str, Vec<u8>)> = vec![("01-start", window.picture())];
    let boxes_start = window.boxes();
    window.press(SAMPLE_TASKS[1].1)?;
    frames.push(("02-second-task", window.picture()));
    let boxes_second = window.boxes();
    window.press(SAMPLE_TASKS[2].1)?;
    frames.push(("03-third-task", window.picture()));
    window.press(SAMPLE_TASKS[3].1)?;
    frames.push(("04-fourth-task", window.picture()));
    window.press(SAMPLE_TASKS[0].1)?;
    frames.push(("05-first-task-again", window.picture()));
    for (name, text) in [
        ("boxes-01-start", &boxes_start),
        ("boxes-02-second-task", &boxes_second),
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
    }
    for (a, b) in [(0, 1), (1, 2), (2, 3)] {
        if frames[a].1 == frames[b].1 {
            return Err(format!(
                "frames {} and {} are equal in bytes",
                frames[a].0, frames[b].0
            ));
        }
    }
    if frames[0].1 != frames[4].1 {
        return Err("choosing the first task again did not give the start frame back".to_owned());
    }
    Ok(
        "two PNG frames written to $CARGO_TARGET_DIR/demo, the neighbouring ones differ, and the first task again gives the start frame back",
    )
}
