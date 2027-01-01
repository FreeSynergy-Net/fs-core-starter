//! The demo window on the real path for the cases: the shared wiring (`demo/wiring.rs`: the real compositor with the fakes of the display
//! kit, the real language-following clock views, the `DemoSink`, a task page of SAMPLE DATA) over the real engine `fs-engine-blinc` in the
//! recorder of the menu window, which keeps the last scene and the last picture for the rows. A press goes through `redraw_if_asked`, so
//! the picture after a press shows what the sink wrote. C9's workflow start replaces `DemoSink` later.
//!
//! Pattern: Fixture builder (one window, scripted inputs) over the shared wiring.

use fs_core_compositor::windows::{ActionRequest, InputOutcome};
use fs_core_compositor_contract::WindowRef;
use fs_core_engine_contract::{Gesture, KeyName, Node, Point, RawInput, SlotValue};
use fs_engine_blinc::{BlincEngine, BlincRaster};
use std::sync::{Arc, Mutex, PoisonError};

use crate::runner::demo::text::{DESCRIPTION, TASK_FORM, sample_page};
use crate::runner::demo::wiring::{Frontend, Page, Wired};
use crate::runner::menu_window::{Last, Recorder, collect, label_of};

/// One open demo window.
pub struct DemoWindow {
    wired: Wired<Recorder>,
    last: Arc<Mutex<Last>>,
    window: WindowRef,
}

impl DemoWindow {
    /// Opens the window: English, the instant 12:30 on Monday, the status line with the sample-data notice.
    pub fn open() -> Result<Self, String> {
        let last = Arc::new(Mutex::new(Last::default()));
        let engine = Recorder {
            inner: Arc::new(BlincEngine::new(BlincRaster)),
            last: last.clone(),
        };
        let frontends = [Frontend {
            urn: "urn:fs:frontend:demo-window:1",
            description: DESCRIPTION,
        }];
        let pages = vec![Page {
            module: "tasks",
            form: TASK_FORM,
            page: sample_page(),
        }];
        let wired = Wired::new(engine, &frontends, pages)?;
        let window = wired.open(0)?;
        Ok(Self {
            wired,
            last,
            window,
        })
    }

    /// The bytes (PNG) of the last picture the engine drew.
    pub fn picture(&self) -> Vec<u8> {
        self.last.lock().expect("the note lock").bytes.clone()
    }

    /// Every text slot of the last scene, in tree order.
    pub fn texts(&self) -> Vec<String> {
        fn walk(node: &Node, out: &mut Vec<String>) {
            for slot in &node.slots {
                if let SlotValue::Text(text) = &slot.value {
                    out.push(text.as_str().to_owned());
                }
            }
            node.children.iter().for_each(|child| walk(child, out));
        }
        let mut all = Vec::new();
        if let Some(root) = &self.last.lock().expect("the note lock").root {
            walk(root, &mut all);
        }
        all
    }

    /// The requests the sink was handed so far.
    pub fn handed(&self) -> Vec<ActionRequest> {
        self.wired
            .handed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The press on the centre of the entry or item with the words `label`.
    pub fn press(&self, label: &str) -> Result<InputOutcome, String> {
        let mut all = Vec::new();
        if let Some(root) = &self.last.lock().expect("the note lock").root {
            collect(root, &mut all);
        }
        let node = all
            .into_iter()
            .find(|n| label_of(n).as_deref() == Some(label))
            .ok_or_else(|| format!("no entry {label} in the scene"))?;
        let g = node.geometry;
        let x = g.x() + i32::try_from(g.width() / 2).unwrap_or(0);
        let y = g.y() + i32::try_from(g.height() / 2).unwrap_or(0);
        self.wired
            .input(
                self.window,
                RawInput {
                    position: Some(Point { x, y }),
                    gesture: Gesture::Press(Point { x, y }),
                },
            )
            .and_then(|outcome| self.wired.redraw_if_asked().map(|()| outcome))
    }

    /// One key (`escape`), no repeat.
    pub fn key(&self, word: &str) -> Result<InputOutcome, String> {
        let key = KeyName::parse(word).map_err(|e| format!("{e:?}"))?;
        self.wired.input(
            self.window,
            RawInput {
                position: None,
                gesture: Gesture::Key { key, repeat: false },
            },
        )
    }

    /// The language object of the person changes to `tag`; the clock views follow, the next draw shows it.
    pub fn change_language(&self, tag: &str) -> Result<(), String> {
        self.wired.change_language(tag)?;
        self.wired.redraw_if_asked()
    }
}
