//! The host of the live demo: it opens the two windows inside the first build, draws them again on every build, hands the input to the
//! real compositor, reads the events for a closed window and keeps the clock of the desktop in the clock views (one check a second).
//!
//! Pattern: Port implementation (`LiveHost`) over the shared wiring.

use std::sync::Arc;
use std::time::Duration;

use fs_core_compositor_contract::{Engine, EngineEvent, EventCursor, WindowRef};
use fs_core_engine_contract::{DrawTarget, Gesture, RawInput};
use fs_engine_blinc::live::{LiveHost, LiveWindow, Presenting};
use fs_engine_blinc::{BlincEngine, WindowRaster};
use fs_module_clock_window::Instant;
use std::sync::atomic::Ordering;

use crate::SIZES;
use crate::demo::views::DemoViews;
use crate::demo::wiring::Wired;

/// The two windows of the demo: the demo window first, then Runs.
pub struct DemoHost {
    wired: Wired<BlincEngine<WindowRaster>>,
    windows: Vec<(WindowRef, DrawTarget)>,
    main: Option<WindowRef>,
    cursor: EventCursor,
}

impl DemoHost {
    /// The host over the wired demo (nothing is opened yet).
    pub fn new(wired: Wired<BlincEngine<WindowRaster>>) -> Self {
        Self {
            wired,
            windows: Vec::new(),
            main: None,
            cursor: EventCursor::first(),
        }
    }

    /// Reads the events since the last build: a closed window leaves the list; the closing of the demo window ends the loop.
    fn closed(&mut self) -> Result<bool, String> {
        let batch = self
            .wired
            .compositor
            .as_subject(self.wired.person.clone())
            .events(self.cursor)
            .map_err(|e| format!("events: {:?}", e.code()))?;
        self.cursor = batch.next;
        let mut main_closed = false;
        for event in batch.events {
            if let EngineEvent::WindowClosed { window, .. } = event {
                self.windows.retain(|(known, _)| *known != window);
                main_closed |= Some(window) == self.main;
            }
        }
        Ok(main_closed)
    }
}

impl LiveHost for DemoHost {
    fn open(&mut self) -> Result<(), String> {
        for (index, (width, height)) in SIZES.iter().enumerate() {
            let window = self.wired.open_sized(index, *width, *height)?;
            let target = WindowRaster::latest().ok_or("the window was not presented")?;
            if index == 0 {
                self.main = Some(window);
            }
            self.windows.push((window, target));
        }
        Ok(())
    }

    fn redraw(&mut self) -> Result<Presenting, String> {
        // the answer of the clock thread and of the sink is taken now: every window is drawn again anyway (an element is shown once)
        self.wired.views.take_redraw();
        let closed = self.closed()?;
        if closed {
            return Ok(Presenting::Close);
        }
        self.wired.redraw_all()?;
        Ok(Presenting::Keep)
    }

    fn input(&mut self, target: DrawTarget, raw: RawInput) -> bool {
        let Some((window, _)) = self.windows.iter().find(|(_, known)| *known == target) else {
            return false;
        };
        let moved = matches!(raw.gesture, Gesture::Move(_));
        if let Err(why) = self.wired.input(*window, raw) {
            eprintln!("demo window: {why}");
            return false;
        }
        !moved
    }
}

/// The time and the day of the desktop as `HH:MM` and the English day name (the `date` tool; the clock views word them by language).
fn desktop_instant() -> Option<Instant> {
    let out = std::process::Command::new("date")
        .arg("+%H:%M|%A")
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let (time, day) = text.trim().split_once('|')?;
    Some(Instant {
        time: time.to_owned(),
        day: day.to_owned(),
    })
}

/// Starts the clock thread: one check a second; only a changed minute sets the clock views and wakes the window.
pub fn start_clock(views: Arc<DemoViews>) {
    std::thread::spawn(move || {
        let mut shown: Option<(String, String)> = None;
        loop {
            if let Some(now) = desktop_instant() {
                let key = (now.time.clone(), now.day.clone());
                if shown.as_ref() != Some(&key) {
                    shown = Some(key);
                    views.clock.set_instant(now);
                    views.redraw.store(true, Ordering::SeqCst);
                    LiveWindow::wake();
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}
