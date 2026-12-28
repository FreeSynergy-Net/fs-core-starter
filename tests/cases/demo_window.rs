//! The demo window on the real path: the real compositor (display kit fakes for the door, the clock and the description source), the real
//! engine `fs-engine-blinc`, the real language-following clock views of `fs-module-clock-window`, a task page of SAMPLE DATA served by
//! `FakeModuleLink`, and a `DemoSink` behind the port `ActionSink`. One views adapter serves the clock views AND the status line, so the sink can
//! write the status text; the sink then asks for a redraw and the harness calls `redraw_all`. The workflow starter of fs-module-workflow replaces `DemoSink` later.
//!
//! Pattern: Adapter (one `Views` over the clock and the status) + Port (`ActionSink`) + Fixture builder (one window, scripted inputs).

use fs_compositor::compose::ComposeSettings;
use fs_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_compositor::windows::{
    ActionRequest, Compositor, CompositorLimits, Connection, InputOutcome, Parts, PortSet,
};
use fs_compositor_contract::{ActorRef, Engine, FrontendRef, OpenWindow, WindowRef};
use fs_compositor_kit::{
    FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource, RecordingDraw,
    SharedLink,
};
use fs_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine_contract::{
    BlockName, ConnectionAudience, Gesture, KeyName, Node, Point, RawInput, SlotValue,
};
use fs_core_object_text::{LanguageChoice, LanguageOwner};
use fs_core_registry::live::{Owner, Revision};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_engine_blinc::{BlincEngine, BlincRaster};
use fs_module_clock_window::{Instant, LanguageClockViews};
use fs_object_language_tag::Language;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use crate::runner::demo_views::{DemoSink, DemoViews, SharedDemo, Status};
use crate::runner::demo_window_text::{
    DESCRIPTION, ENGINE_BLOCKS, FIRST_STATUS, PLACE_BLOCKS, TASK_FORM, sample_page,
};
use crate::runner::menu_window::{Last, Recorder, collect, label_of};

type Ports = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    Connection<RecordingDraw<Recorder>>,
    SharedLink,
    DemoSink,
    FakeNonceSource,
    SharedDemo,
>;

/// The shared texts of the shell the host hands to the compositor (SAMPLE: English; the shared texts crate is the real source later).
fn shared_texts() -> fs_compositor::compose::SharedTexts {
    let name = |t: &str| fs_compositor::description::Name::parse(t).expect("a name");
    fs_compositor::compose::SharedTexts::new()
        .with(name("shell-menu-program"), name("en"), "Program")
        .with(name("shell-quit"), name("en"), "Quit")
}

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

fn host() -> Owner {
    Owner::new("fs-object-host")
}

fn choice(tag: &str) -> Result<LanguageChoice, String> {
    let language = Language::parse(tag).map_err(|why| format!("{tag}: {why:?}"))?;
    Ok(LanguageChoice::new(language, "auto"))
}

/// One open demo window.
pub struct DemoWindow {
    compositor: Compositor<Ports>,
    last: Arc<Mutex<Last>>,
    views: Arc<DemoViews>,
    handed: Arc<Mutex<Vec<ActionRequest>>>,
    language: Mutex<(LanguageOwner, u64)>,
    person: PersonRef,
    window: WindowRef,
}

impl DemoWindow {
    /// Opens the window: English, the instant 12:30 on Monday, the status line with the sample-data notice.
    pub fn open() -> Result<Self, String> {
        let known = KnownBlocks::from_names(PLACE_BLOCKS).map_err(|e| format!("{e:?}"))?;
        let described = read_description(DESCRIPTION, &known, ReadLimits::default())
            .map_err(|e| format!("the description is refused: {e:?}"))?;
        let frontend = FrontendRef(reference("urn:fs:frontend:demo-window:1"));
        let source = FakeDescriptionSource::new().with(frontend.clone(), described);
        let last = Arc::new(Mutex::new(Last::default()));
        let engine = Recorder {
            inner: Arc::new(BlincEngine::new(BlincRaster)),
            last: last.clone(),
        };
        let blocks = ENGINE_BLOCKS
            .iter()
            .map(|b| BlockName::parse(b).expect("a block name"))
            .collect();
        let clock = LanguageClockViews::new(host(), None, "mono".to_owned(), || 0);
        let first = LanguageOwner::new(choice("en")?, Revision(1));
        clock.apply(&host(), first.snapshot());
        clock.set_instant(Instant {
            time: "12:30".to_owned(),
            day: "Monday".to_owned(),
        });
        let views = Arc::new(DemoViews {
            clock,
            status: Mutex::new(Status {
                text: FIRST_STATUS.to_owned(),
                problem: false,
            }),
            redraw: AtomicBool::new(false),
        });
        let handed = Arc::new(Mutex::new(Vec::new()));
        let link = Arc::new(FakeModuleLink::new());
        link.admit_everywhere(
            Admitted {
                module: ModuleName::parse("task").expect("a module name"),
                need: Need::at_least(1),
            },
            1,
            vec![FormData {
                form: reference(TASK_FORM),
                pages: vec![sample_page().into_bytes()],
            }],
        );
        let parts = Parts {
            descriptions: source,
            door: FakeDoor::new(),
            clock: FakeClock::new(),
            draw: Connection::new(
                RecordingDraw::new(engine, blocks),
                ConnectionAudience::Compositor,
            ),
            link: SharedLink(link),
            sink: DemoSink {
                views: views.clone(),
                handed: handed.clone(),
            },
            ids: FakeNonceSource::new(),
            views: SharedDemo(views.clone()),
        };
        let person = PersonRef {
            id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
            kind: PartyKind::Person,
            frozen_copy: None,
        };
        let compositor = Compositor::new(
            parts,
            CompositorLimits::standard(),
            ComposeSettings::standard().with_shared_texts(shared_texts()),
        );
        let window = compositor
            .as_subject(person.clone())
            .open(OpenWindow::new(frontend, ActorRef(person.clone())))
            .map_err(|e| format!("the window does not open: {:?}", e.code()))?;
        Ok(Self {
            compositor,
            last,
            views,
            handed,
            language: Mutex::new((first, 1)),
            person,
            window,
        })
    }

    /// The bytes (PNG) of the last picture the engine drew.
    pub fn picture(&self) -> Vec<u8> {
        self.last.lock().expect("the note lock").bytes.clone()
    }

    /// The boxes of the last scene, one line per node (block, id, x, y, width, height), and the size of the PNG.
    pub fn boxes(&self) -> String {
        fn walk(node: &Node, depth: usize, out: &mut String) {
            let g = node.geometry;
            out.push_str(&format!(
                "{}{} #{} x={} y={} w={} h={}\n",
                "  ".repeat(depth),
                node.block.as_str(),
                node.id.value(),
                g.x(),
                g.y(),
                g.width(),
                g.height()
            ));
            node.children
                .iter()
                .for_each(|child| walk(child, depth + 1, out));
        }
        let mut out = String::new();
        let png = self.picture();
        if png.len() >= 24 {
            let word =
                |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
            out.push_str(&format!("png {} x {}\n", word(16), word(20)));
        }
        if let Some(root) = &self.last.lock().expect("the note lock").root {
            walk(root, 0, &mut out);
        }
        out
    }

    /// Every text slot of the last scene, in tree order.
    pub fn texts(&self) -> Vec<String> {
        fn walk(node: &Node, out: &mut Vec<String>) {
            for slot in &node.slots {
                match &slot.value {
                    SlotValue::Text(text) => out.push(text.as_str().to_owned()),
                    // the items of a list slot (the fields of a detail page, the items of a checklist)
                    SlotValue::List(items) => items.iter().for_each(|item| walk(item, out)),
                    _ => {}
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
        self.handed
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
        self.input(RawInput {
            position: Some(Point { x, y }),
            gesture: Gesture::Press(Point { x, y }),
        })
        .and_then(|outcome| self.redraw_if_asked().map(|()| outcome))
    }

    /// One key (`escape`), no repeat.
    pub fn key(&self, word: &str) -> Result<InputOutcome, String> {
        let key = KeyName::parse(word).map_err(|e| format!("{e:?}"))?;
        self.input(RawInput {
            position: None,
            gesture: Gesture::Key { key, repeat: false },
        })
    }

    /// The language object of the person changes to `tag`; the clock views follow, the next draw shows it.
    pub fn change_language(&self, tag: &str) -> Result<(), String> {
        let mut state = self.language.lock().unwrap_or_else(PoisonError::into_inner);
        state.1 += 1;
        let revision = Revision(state.1);
        let update = state
            .0
            .change(choice(tag)?, revision)
            .map_err(|e| format!("{e:?}"))?
            .ok_or("the owner made no update for the change")?;
        self.views.clock.apply(&host(), update);
        // The weekday is formatted by the caller until the clock window formats day names through the person's language.
        self.views.clock.set_instant(Instant {
            time: "12:30".to_owned(),
            day: if tag.starts_with("de") {
                "Montag"
            } else {
                "Monday"
            }
            .to_owned(),
        });
        self.views.redraw.store(true, Ordering::SeqCst);
        drop(state);
        self.redraw_if_asked()
    }

    fn redraw_if_asked(&self) -> Result<(), String> {
        if !self.views.take_redraw() {
            return Ok(());
        }
        let redrawn = self
            .compositor
            .as_subject(self.person.clone())
            .redraw_all()
            .map_err(|e| format!("the redraw is refused: {:?}", e.code()))?;
        if redrawn.failed.is_empty() {
            Ok(())
        } else {
            Err(format!("a window did not redraw: {:?}", redrawn.failed))
        }
    }

    fn input(&self, raw: RawInput) -> Result<InputOutcome, String> {
        self.compositor
            .as_subject(self.person.clone())
            .input(self.window, raw)
            .map_err(|e| format!("the input is refused: {:?}", e.code()))
    }
}
