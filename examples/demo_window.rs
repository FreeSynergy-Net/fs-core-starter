//! The LIVE demo window: opens the demo window (menu File > Open/Quit, the four SAMPLE tasks, the clock in the language of the language
//! object, the status line) and a second window "Runs" (hand-made run rows) in ONE real window of the desktop. Pressing a task hands it
//! to the `DemoSink` (status line "started: <title>"); Quit closes. It needs a display and a graphics adapter; the tasks are SAMPLE DATA.
//!
//! Start: `/srv/FreeSynergy/.scratch/c14/start-demo-window.sh`.
//!
//! Pattern: Composition root - the shared wiring (`tests/cases/demo`), the live engine (`fs-engine-blinc`), the clock thread, the loop.

#[path = "../tests/cases/demo/mod.rs"]
mod demo;
mod live;
mod runs;

use fs_engine_blinc::live::{LiveWindow, WindowConfig, desktop_size};
use fs_engine_blinc::{BlincEngine, WindowRaster};

use demo::text::{DESCRIPTION, TASK_FORM, sample_page};
use demo::wiring::{Frontend, Page, Wired};

/// The size of the demo window and of the Runs window.
pub const SIZES: [(u32, u32); 2] = [(560, 420), (420, 420)];

fn main() {
    if let Err(why) = run() {
        eprintln!("demo window: {why}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let frontends = [
        Frontend {
            urn: "urn:fs:frontend:demo-window:1",
            description: DESCRIPTION,
        },
        Frontend {
            urn: "urn:fs:frontend:demo-runs:1",
            description: runs::DESCRIPTION,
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
            form: runs::FORM,
            page: runs::page(&runs::sample_runs()),
        },
    ];
    let wired = Wired::new(BlincEngine::new(WindowRaster), &frontends, pages)?;
    live::start_clock(wired.views.clone());
    let (width, height) = desktop_size(&SIZES);
    let config = WindowConfig {
        title: "FreeSynergy demo (SAMPLE DATA)".to_owned(),
        width,
        height,
        ..WindowConfig::default()
    };
    LiveWindow::run(config, live::DemoHost::new(wired))
}
