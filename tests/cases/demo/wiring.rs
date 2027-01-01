//! The wiring of the demo: the real compositor behind the fakes of the display kit (door, clock, description source, module link), the
//! language-following clock views of `fs-module-clock-window`, the `DemoSink`, and ANY engine (`EngineDraw`) that draws. Several
//! frontends (windows) can be described and several module pages served; each `open` makes one window.
//!
//! Pattern: Fixture builder (generic over the engine).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use fs_core_compositor::compose::ComposeSettings;
use fs_core_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_compositor::windows::{
    ActionRequest, Compositor, CompositorLimits, Connection, InputOutcome, Parts, PortSet,
};
use fs_core_compositor_contract::{
    ActorRef, Engine, FrontendRef, OpenWindow, Placement, Size, WindowRef,
};
use fs_core_compositor_kit::{
    FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource, RecordingDraw,
    SharedLink,
};
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine_contract::{BlockName, ConnectionAudience, EngineDraw, RawInput};
use fs_core_object_text::{LanguageChoice, LanguageOwner};
use fs_core_registry::live::{Owner, Revision};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_module_clock_window::{Instant, LanguageClockViews};
use fs_object_language_tag::Language;

use super::text::{ENGINE_BLOCKS, FIRST_STATUS, PLACE_BLOCKS};
use super::views::{DemoSink, DemoViews, SharedDemo, Status};

/// The ports of the demo over the engine `E`.
pub type DemoPorts<E> = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    Connection<RecordingDraw<E>>,
    SharedLink,
    DemoSink,
    FakeNonceSource,
    SharedDemo,
>;

/// One window description: its frontend reference and its text.
pub struct Frontend<'a> {
    /// The reference of the frontend (`urn:fs:frontend:...`).
    pub urn: &'a str,
    /// The description (TOML).
    pub description: &'a str,
}

/// One page of records a module serves (SAMPLE DATA in the demo).
pub struct Page {
    /// The module that serves it.
    pub module: &'static str,
    /// The form of the records.
    pub form: &'static str,
    /// The page text.
    pub page: String,
}

/// The reference parsed (the demo's own constants are valid).
pub fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

fn host() -> Owner {
    Owner::new("fs-object-host")
}

fn choice(tag: &str) -> Result<LanguageChoice, String> {
    let language = Language::parse(tag).map_err(|why| format!("{tag}: {why:?}"))?;
    Ok(LanguageChoice::new(language, "auto"))
}

/// The wired demo: the compositor, the shared views, the hand-offs the sink got.
pub struct Wired<E: EngineDraw + Send + Sync + 'static> {
    /// The real compositor.
    pub compositor: Compositor<DemoPorts<E>>,
    /// The clock and status views.
    pub views: Arc<DemoViews>,
    /// The requests the sink was handed.
    pub handed: Arc<Mutex<Vec<ActionRequest>>>,
    /// The person of the demo.
    pub person: PersonRef,
    language: Mutex<(LanguageOwner, u64)>,
    frontends: Vec<FrontendRef>,
}

impl<E: EngineDraw + Send + Sync + 'static> Wired<E> {
    /// Wires the demo: English, the instant 12:30 on Monday, the status line with the sample-data notice.
    ///
    /// # Errors
    /// The words of the first failure (a description that is refused, a bad language tag).
    pub fn new(engine: E, frontends: &[Frontend<'_>], pages: Vec<Page>) -> Result<Self, String> {
        let known = KnownBlocks::from_names(PLACE_BLOCKS).map_err(|e| format!("{e:?}"))?;
        let mut source = FakeDescriptionSource::new();
        let mut refs = Vec::new();
        for frontend in frontends {
            let described =
                read_description(frontend.description, &known, ReadLimits::default())
                    .map_err(|e| format!("the description {} is refused: {e:?}", frontend.urn))?;
            let reference = FrontendRef(reference(frontend.urn));
            source = source.with(reference.clone(), described);
            refs.push(reference);
        }
        let blocks = ENGINE_BLOCKS
            .iter()
            .map(|b| BlockName::parse(b).expect("a block name"))
            .collect();
        let clock = LanguageClockViews::new(host(), None, || 0);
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
        for page in pages {
            link.admit_everywhere(
                Admitted {
                    module: ModuleName::parse(page.module).expect("a module name"),
                    need: Need::at_least(1),
                },
                1,
                vec![FormData {
                    form: reference(page.form),
                    pages: vec![page.page.into_bytes()],
                }],
            );
        }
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
            ComposeSettings::standard(),
        );
        Ok(Self {
            compositor,
            views,
            handed,
            person,
            language: Mutex::new((first, 1)),
            frontends: refs,
        })
    }

    /// Opens the window of the `index`-th frontend (it is drawn once on the engine).
    ///
    /// # Errors
    /// The words of the refusal.
    pub fn open(&self, index: usize) -> Result<WindowRef, String> {
        let frontend = self
            .frontends
            .get(index)
            .ok_or_else(|| format!("no frontend {index}"))?
            .clone();
        self.compositor
            .as_subject(self.person.clone())
            .open(OpenWindow::new(frontend, ActorRef(self.person.clone())))
            .map_err(|e| format!("the window does not open: {:?}", e.code()))
    }

    /// Opens the window of the `index`-th frontend at the size `width` x `height` (the live window needs the sizes before it opens).
    ///
    /// # Errors
    /// The words of the refusal.
    pub fn open_sized(&self, index: usize, width: u32, height: u32) -> Result<WindowRef, String> {
        let frontend = self
            .frontends
            .get(index)
            .ok_or_else(|| format!("no frontend {index}"))?
            .clone();
        let size = Size::new(width, height, CompositorLimits::standard().ceiling())
            .map_err(|e| format!("the size is refused: {:?}", e.code()))?;
        let request = OpenWindow::new(frontend, ActorRef(self.person.clone())).placed(Placement {
            position: None,
            size: Some(size),
        });
        self.compositor
            .as_subject(self.person.clone())
            .open(request)
            .map_err(|e| format!("the window does not open: {:?}", e.code()))
    }

    /// One input for a window.
    ///
    /// # Errors
    /// The words of the refusal.
    pub fn input(&self, window: WindowRef, raw: RawInput) -> Result<InputOutcome, String> {
        self.compositor
            .as_subject(self.person.clone())
            .input(window, raw)
            .map_err(|e| format!("the input is refused: {:?}", e.code()))
    }

    /// Draws every window again (every window gets a new picture).
    ///
    /// # Errors
    /// The words of the refusal, or of a window that did not draw.
    pub fn redraw_all(&self) -> Result<(), String> {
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

    /// Draws again only if a view or the sink asked since the last time.
    ///
    /// # Errors
    /// As [`Self::redraw_all`].
    pub fn redraw_if_asked(&self) -> Result<(), String> {
        if self.views.take_redraw() {
            self.redraw_all()
        } else {
            Ok(())
        }
    }

    /// The language object of the person changes to `tag`; the clock views follow and the next draw shows it.
    ///
    /// # Errors
    /// The words of the failure.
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
        self.views.redraw.store(true, Ordering::SeqCst);
        Ok(())
    }
}
