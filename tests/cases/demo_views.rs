//! The shared state of the demo window: ONE `Views` adapter that serves the clock views (the real `LanguageClockViews`) AND the status line
//! (`status-text`, `status-problem`), and the `DemoSink` behind the port `ActionSink` that writes "started: <task title>" into the status line
//! and asks for a redraw. The workflow starter of fs-module-workflow (the generic act call) replaces `DemoSink` later; the port stays.
//!
//! Pattern: Adapter (one `Views` over two sources) + Port (`ActionSink`).

use fs_core_compositor::description::Name;
use fs_core_compositor::windows::{ActionAnswer, ActionRequest, ActionSink, Actor, Views};
use fs_core_compositor_contract::{EngineCode, EngineRefusal, refuse};
use fs_core_compositor_sources::Caller;
use fs_core_value::PersonRef;
use fs_module_clock_window::LanguageClockViews;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::runner::demo_window_text::SAMPLE_TASKS;

/// The status line: its text and whether it shows a problem.
pub struct Status {
    pub text: String,
    pub problem: bool,
}

/// The clock views and the status views in one place (shared state): the compositor asks, the sink writes.
pub struct DemoViews {
    pub clock: LanguageClockViews,
    pub status: Mutex<Status>,
    pub redraw: AtomicBool,
}

impl DemoViews {
    fn say(&self, text: String, problem: bool) {
        *self.status.lock().unwrap_or_else(PoisonError::into_inner) = Status { text, problem };
        self.redraw.store(true, Ordering::SeqCst);
    }

    pub fn take_redraw(&self) -> bool {
        self.redraw.swap(false, Ordering::SeqCst)
    }
}

impl Views for DemoViews {
    fn text(&self, caller: &Caller, view: &Name) -> Option<String> {
        match view.as_str() {
            "status-text" => Some(
                self.status
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .text
                    .clone(),
            ),
            "status-problem" => self
                .status
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .problem
                .then(|| "problem".to_owned()),
            _ => self.clock.text(caller, view),
        }
    }
}

/// The views as the port wants them (a clone shares the state).
#[derive(Clone)]
pub struct SharedDemo(pub Arc<DemoViews>);

impl Views for SharedDemo {
    fn text(&self, caller: &Caller, view: &Name) -> Option<String> {
        self.0.text(caller, view)
    }
}

/// The demo sink: writes "started: <task title>" into the status line and asks for a redraw. A record it does not know sets the problem.
#[derive(Clone)]
pub struct DemoSink {
    pub views: Arc<DemoViews>,
    pub handed: Arc<Mutex<Vec<ActionRequest>>>,
}

impl ActionSink for DemoSink {
    fn hand_off(
        &self,
        _subject: &PersonRef,
        _actor: &Actor,
        request: ActionRequest,
    ) -> Result<ActionAnswer, EngineRefusal> {
        let title = request
            .record
            .as_ref()
            .and_then(|record| SAMPLE_TASKS.iter().find(|(id, _)| *id == record.as_str()))
            .map(|(_, title)| *title);
        self.handed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(request);
        if let Some(title) = title {
            self.views.say(format!("started: {title}"), false);
            Ok(ActionAnswer::Done)
        } else {
            self.views.say("no such task".to_owned(), true);
            Err(refuse(EngineCode::TargetUnknown))
        }
    }
}
