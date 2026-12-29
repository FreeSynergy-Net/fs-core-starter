//! The LIVE demo window: opens the demo window (menu File > Open/Quit, the four SAMPLE tasks, the clock in the language of the language
//! object, the status line) in ONE real window of the desktop. Pressing a task hands it to the `DemoSink` (status line `started: <title>`);
//! Quit or the close button ends it. It needs a display and a graphics adapter; the tasks are SAMPLE DATA.
//!
//! Start: `/srv/FreeSynergy/.scratch/c14/start-demo-window.sh`.
//!
//! Pattern: Composition root - the texts and the views of the demo case (`tests/cases/demo_*.rs`, shared by path), the live engine
//! (`fs-engine-blinc`), the clock thread and the loop; the host port `LiveHost` is implemented by `DemoHost`.

#[path = "../tests/cases/demo_views.rs"]
mod demo_views;
#[path = "../tests/cases/demo_window_text.rs"]
pub mod demo_window_text;

/// The path the views of the demo case read their texts from.
mod runner {
    pub use crate::demo_window_text;
}

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fs_compositor::compose::ComposeSettings;
use fs_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_compositor::windows::{Compositor, CompositorLimits, Connection, Parts, PortSet};
use fs_compositor_contract::{
    ActorRef, Engine, EngineEvent, EventCursor, FrontendRef, OpenWindow, WindowRef,
};
use fs_compositor_kit::{
    FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource, RecordingDraw,
    SharedLink,
};
use fs_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine_contract::{
    BlockName, ConnectionAudience, DisplayText, DrawTarget, EngineFailure, Gesture, Presenting,
    RawInput, SceneRefusal, WindowHost, WindowSpec, engine_failed,
};
use fs_core_object_text::{LanguageChoice, LanguageOwner};
use fs_core_registry::live::{Owner, Revision};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_engine_blinc::live::{LiveWindow, desktop_size};
use fs_engine_blinc::{BlincEngine, WindowRaster};
use fs_module_clock_window::{Instant, LanguageClockViews};
use fs_object_language_tag::Language;

use demo_views::{DemoSink, DemoViews, SharedDemo, Status};
use demo_window_text::{
    DESCRIPTION, ENGINE_BLOCKS, FIRST_STATUS, PLACE_BLOCKS, TASK_FORM, sample_page,
};

/// The size of the demo window.
const SIZES: [(u32, u32); 1] = [(800, 600)];

type Ports = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    Connection<RecordingDraw<BlincEngine<WindowRaster>>>,
    SharedLink,
    DemoSink,
    FakeNonceSource,
    SharedDemo,
>;

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

fn host_owner() -> Owner {
    Owner::new("fs-object-host")
}

/// The demo over the real compositor and the live engine: the window opens in the first build of the loop.
struct DemoHost {
    compositor: Compositor<Ports>,
    views: Arc<DemoViews>,
    person: PersonRef,
    frontend: FrontendRef,
    window: Option<(WindowRef, DrawTarget)>,
    cursor: EventCursor,
}

impl DemoHost {
    fn new() -> Result<Self, String> {
        let known = KnownBlocks::from_names(PLACE_BLOCKS).map_err(|e| format!("{e:?}"))?;
        let described = read_description(DESCRIPTION, &known, ReadLimits::default())
            .map_err(|e| format!("the description is refused: {e:?}"))?;
        let frontend = FrontendRef(reference("urn:fs:frontend:demo-window:1"));
        let source = FakeDescriptionSource::new().with(frontend.clone(), described);
        let blocks = ENGINE_BLOCKS
            .iter()
            .map(|b| BlockName::parse(b).expect("a block name"))
            .collect();
        let tag = desktop_language();
        let language = Language::parse(tag).map_err(|why| format!("{tag}: {why:?}"))?;
        let first = LanguageOwner::new(LanguageChoice::new(language, "auto"), Revision(1));
        let clock = LanguageClockViews::new(host_owner(), None, "mono".to_owned(), || 0);
        clock.apply(&host_owner(), first.snapshot());
        let views = Arc::new(DemoViews {
            clock,
            status: Mutex::new(Status {
                text: FIRST_STATUS.to_owned(),
                problem: false,
            }),
            redraw: AtomicBool::new(false),
        });
        let link = Arc::new(FakeModuleLink::new());
        link.admit_everywhere(
            Admitted {
                module: ModuleName::parse("tasks").expect("a module name"),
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
                RecordingDraw::new(BlincEngine::new(WindowRaster), blocks),
                ConnectionAudience::Compositor,
            ),
            link: SharedLink(link),
            sink: DemoSink {
                views: views.clone(),
                handed: Arc::new(Mutex::new(Vec::new())),
            },
            ids: FakeNonceSource::new(),
            views: SharedDemo(views.clone()),
        };
        let person = PersonRef {
            id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
            kind: PartyKind::Person,
            frozen_copy: None,
        };
        Ok(Self {
            compositor: Compositor::new(
                parts,
                CompositorLimits::standard(),
                ComposeSettings::standard(),
            ),
            views,
            person,
            frontend,
            window: None,
            cursor: EventCursor::first(),
        })
    }

    /// Reads the events since the last build: true when the window was closed (by Quit or the close button of the demo).
    fn closed(&mut self) -> Result<bool, String> {
        let batch = self
            .compositor
            .as_subject(self.person.clone())
            .events(self.cursor)
            .map_err(|e| format!("events: {:?}", e.code()))?;
        self.cursor = batch.next;
        let mine = self.window.map(|(window, _)| window);
        Ok(batch.events.into_iter().any(|event| {
            matches!(event, EngineEvent::WindowClosed { window, .. } if Some(window) == mine)
        }))
    }
}

impl DemoHost {
    fn try_open(&mut self) -> Result<(), String> {
        let window = self
            .compositor
            .as_subject(self.person.clone())
            .open(OpenWindow::new(
                self.frontend.clone(),
                ActorRef(self.person.clone()),
            ))
            .map_err(|e| format!("the window does not open: {:?}", e.code()))?;
        let target = WindowRaster::latest().ok_or("the window was not presented")?;
        self.window = Some((window, target));
        Ok(())
    }

    fn try_redraw(&mut self) -> Result<Presenting, String> {
        // the answer of the clock thread and of the sink is taken now: the window is drawn again anyway (an element is shown once)
        self.views.take_redraw();
        if self.closed()? {
            return Ok(Presenting::Close);
        }
        let redrawn = self
            .compositor
            .as_subject(self.person.clone())
            .redraw_all()
            .map_err(|e| format!("the redraw is refused: {:?}", e.code()))?;
        if redrawn.failed.is_empty() {
            Ok(Presenting::Keep)
        } else {
            Err(format!("a window did not redraw: {:?}", redrawn.failed))
        }
    }
}

/// The words of a failure go to standard error; the port gets the coded one.
fn failed(why: &str) -> SceneRefusal {
    eprintln!("live window: {why}");
    engine_failed(EngineFailure::Other)
}

impl WindowHost for DemoHost {
    fn open(&mut self) -> Result<(), SceneRefusal> {
        self.try_open().map_err(|why| failed(&why))
    }

    fn redraw(&mut self) -> Result<Presenting, SceneRefusal> {
        self.try_redraw().map_err(|why| failed(&why))
    }

    fn input(&mut self, target: DrawTarget, raw: RawInput) -> bool {
        let Some((window, known)) = self.window else {
            return false;
        };
        if known != target {
            return false;
        }
        let moved = matches!(raw.gesture, Gesture::Move(_));
        if let Err(why) = self
            .compositor
            .as_subject(self.person.clone())
            .input(window, raw)
        {
            eprintln!("demo window: the input is refused: {:?}", why.code());
            return false;
        }
        !moved
    }
}

/// The weekday names of the two languages of the demo, Monday first. The clock window formats day names through the person's language
/// later; until then the host words the day (SAMPLE: English and German only).
const DAYS: [(&str, [&str; 7]); 2] = [
    (
        "en",
        [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ],
    ),
    (
        "de",
        [
            "Montag",
            "Dienstag",
            "Mittwoch",
            "Donnerstag",
            "Freitag",
            "Samstag",
            "Sonntag",
        ],
    ),
];

/// The language of the desktop for the demo: `de` when `LANG` says German, else `en`.
fn desktop_language() -> &'static str {
    let lang = std::env::var("LANG").unwrap_or_default();
    if lang.starts_with("de") { "de" } else { "en" }
}

/// The time and the day of the desktop as `HH:MM` and the day name in the language of the demo (the `date` tool gives the number).
fn desktop_instant(tag: &str) -> Option<Instant> {
    let out = std::process::Command::new("date")
        .arg("+%H:%M|%u")
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let (time, number) = text.trim().split_once('|')?;
    let index = number.parse::<usize>().ok()?.checked_sub(1)?;
    let names = DAYS.iter().find(|(known, _)| *known == tag)?.1;
    Some(Instant {
        time: time.to_owned(),
        day: (*names.get(index)?).to_owned(),
    })
}

/// Starts the clock thread: one check a second; only a changed minute sets the clock views and wakes the window.
fn start_clock(views: Arc<DemoViews>, tag: &'static str) {
    std::thread::spawn(move || {
        let mut shown: Option<(String, String)> = None;
        loop {
            if let Some(now) = desktop_instant(tag) {
                let key = (now.time.clone(), now.day.clone());
                if shown.as_ref() != Some(&key) {
                    shown = Some(key);
                    views.clock.set_instant(now);
                    views
                        .redraw
                        .store(true, std::sync::atomic::Ordering::SeqCst);
                    LiveWindow::wake();
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}

fn main() {
    let run = || -> Result<(), String> {
        let host = DemoHost::new()?;
        start_clock(host.views.clone(), desktop_language());
        let (width, height) = desktop_size(&SIZES);
        let title =
            DisplayText::new("FreeSynergy demo (SAMPLE DATA)").map_err(|why| format!("{why:?}"))?;
        let spec =
            WindowSpec::new(title, width, height, false).map_err(|why| format!("{why:?}"))?;
        LiveWindow::run(&spec, host).map_err(|why| format!("{why:?}"))
    };
    if let Err(why) = run() {
        eprintln!("demo window: {why}");
        std::process::exit(1);
    }
}
