//! Group `demo-live-`: what of the live demo runs without a display. Rows: the Runs window lists the hand-made runs and their steps; the
//! two windows of the demo are presented by the live raster (no bytes, two targets, their sizes), a closed window is not presented any
//! more. The real window, the real input and the clock tick need a display and are NOT covered here.
//!
//! Pattern: Table of rows - one function per row over the shared wiring.

use std::sync::{Arc, Mutex};

use fs_core_compositor_contract::Engine;
use fs_core_engine_contract::{Node, SlotValue};
use fs_engine_blinc::{BlincEngine, BlincRaster, WindowRaster};

use crate::runner::demo::text::{DESCRIPTION, TASK_FORM, sample_page};
use crate::runner::demo::wiring::{Frontend, Page, Wired};
use crate::runner::menu_window::{Last, Recorder};
use crate::runner::rows::{Row, Verdict, green, red};

/// The rows of the group.
pub const ROWS: [Row; 2] = [
    Row {
        id: "demo-live-runs-window-lists-runs",
        check: |_| verdict(runs_window_lists_runs()),
    },
    Row {
        id: "demo-live-two-windows-presented",
        check: |_| verdict(two_windows_presented()),
    },
];

fn verdict(result: Result<&'static str, String>) -> Verdict {
    match result {
        Ok(why) => green(why),
        Err(why) => red(why),
    }
}

/// The frontends and pages of the live demo, as the example wires them.
fn wiring<E: fs_core_engine_contract::EngineDraw + Send + Sync + 'static>(
    engine: E,
) -> Result<Wired<E>, String> {
    let frontends = [
        Frontend {
            urn: "urn:fs:frontend:demo-window:1",
            description: DESCRIPTION,
        },
        Frontend {
            urn: "urn:fs:frontend:demo-runs:1",
            description: crate::runner::demo_live_runs::DESCRIPTION,
        },
    ];
    let pages = vec![
        Page {
            module: "tasks",
            form: TASK_FORM,
            page: sample_page(),
        },
        Page {
            module: "runs",
            form: crate::runner::demo_live_runs::FORM,
            page: crate::runner::demo_live_runs::page(&crate::runner::demo_live_runs::sample_runs()),
        },
    ];
    Wired::new(engine, &frontends, pages)
}

fn texts(node: &Node, out: &mut Vec<String>) {
    for slot in &node.slots {
        if let SlotValue::Text(text) = &slot.value {
            out.push(text.as_str().to_owned());
        }
    }
    node.children.iter().for_each(|child| texts(child, out));
}

/// The Runs window draws one item per run and one per step, with the code words.
fn runs_window_lists_runs() -> Result<&'static str, String> {
    let last = Arc::new(Mutex::new(Last::default()));
    let engine = Recorder {
        inner: Arc::new(BlincEngine::new(BlincRaster)),
        last: last.clone(),
    };
    let wired = wiring(engine)?;
    wired.open_sized(1, 420, 420)?;
    let mut all = Vec::new();
    if let Some(root) = &last.lock().expect("the note lock").root {
        texts(root, &mut all);
    }
    for wanted in [
        "new-task by person:a: done",
        "1 tasks.create: object",
        "invite-guest by person:b: refused",
        "2 tasks.link: not-sent: wire-closed",
        "copy-task by person:c: running",
    ] {
        if !all.iter().any(|t| t.trim() == wanted) {
            return Err(format!("{wanted:?} is not in the Runs window: {all:?}"));
        }
    }
    Ok(
        "the Runs window draws one item per run and one per step (the code words, no text object source yet)",
    )
}

/// The live raster presents both windows (no bytes), and a closed window is forgotten.
fn two_windows_presented() -> Result<&'static str, String> {
    WindowRaster::leave_loop();
    WindowRaster::enter_loop();
    let wired = wiring(BlincEngine::new(WindowRaster))?;
    let main = wired.open_sized(0, 560, 420)?;
    let runs = wired.open_sized(1, 420, 420)?;
    let targets = WindowRaster::targets();
    if targets.len() != 2 || targets[0] == targets[1] {
        return Err(format!("two different targets were expected: {targets:?}"));
    }
    wired.redraw_all()?;
    let presented = WindowRaster::take_all();
    let sizes: Vec<_> = presented.iter().map(|p| (p.width, p.height)).collect();
    if sizes != vec![(560, 420), (420, 420)] {
        return Err(format!("sizes {sizes:?}"));
    }
    wired
        .compositor
        .as_subject(wired.person.clone())
        .close(runs)
        .map_err(|e| format!("close: {:?}", e.code()))?;
    if WindowRaster::targets() != vec![targets[0]] {
        return Err(format!(
            "after the close of Runs: {:?}",
            WindowRaster::targets()
        ));
    }
    let _ = main;
    WindowRaster::leave_loop();
    Ok(
        "the live raster presents two targets with their sizes and forgets the target of a closed window",
    )
}
