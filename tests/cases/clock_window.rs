//! The window of the clock on the real path: the real compositor (its ports are the fakes of the display kit, because the door, the
//! description source and the live view of the clock belong to other parts) draws through the real engine `fs-engine-blinc`. The description
//! of the window is ONE `text` block bound to two views: the displayed time and the style `mono`.
//!
//! Pattern: Fixture builder - one compositor over the real engine, one function that shows a time and renders the window.

use fs_core_compositor::compose::ComposeSettings;
use fs_core_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_compositor::windows::{Compositor, CompositorLimits, Connection, Parts, PortSet};
use fs_core_compositor_contract::{
    ActorRef, Engine, FrontendRef, LookRef, OpenWindow, Picture, Size, SizeCeiling, Target,
};
use fs_core_compositor_kit::{
    FakeActionSink, FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource,
    FakeViews, RecordingDraw, SharedLink,
};
use fs_core_engine_contract::{BlockName, ConnectionAudience};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_engine_blinc::{BlincEngine, BlincRaster};

type Draw = Connection<RecordingDraw<BlincEngine<BlincRaster>>>;
type Ports = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    Draw,
    SharedLink,
    FakeActionSink,
    FakeNonceSource,
    FakeViews,
>;

const DESCRIPTION: &str = r#"
schema = 4
kind = "frontend"
id = "clock-window"
extends = "net.freesynergy.Clock"
title = "clock-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/time"
at = "time"
block = "text"

[[page.place.bind]]
elem = "bind:time/1"
slot = "text"
nth = 0
view = "time-now"

[[page.place.bind]]
elem = "bind:time/2"
slot = "style"
nth = 0
view = "time-style"

[[message]]
elem = "message:title"
key = "clock-title"
lang = "en"
text = "Clock"
"#;

/// The blocks the window description may name (the frame words and the text block of the clock).
const BLOCKS: [&str; 2] = ["app-window", "text"];

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

/// The clock window: a compositor over the real engine and the views the test steers.
pub struct ClockWindow {
    compositor: Compositor<Ports>,
    views: FakeViews,
    person: PersonRef,
    frontend: FrontendRef,
}

impl ClockWindow {
    /// The compositor with the clock description, the real engine and the fakes of the other ports.
    pub fn new() -> Result<Self, String> {
        let known = KnownBlocks::from_names(BLOCKS).map_err(|e| format!("{e:?}"))?;
        let description = read_description(DESCRIPTION, &known, ReadLimits::default())
            .map_err(|e| format!("the clock description is refused: {e:?}"))?;
        let frontend = FrontendRef(reference("urn:fs:frontend:clock:1"));
        let source = FakeDescriptionSource::new().with(frontend.clone(), description);
        let (door, clock, sink) = (FakeDoor::new(), FakeClock::new(), FakeActionSink::new());
        let views = FakeViews::new();
        let blocks = BLOCKS
            .iter()
            .map(|b| BlockName::parse(b).unwrap())
            .collect();
        let draw = RecordingDraw::new(BlincEngine::new(BlincRaster), blocks);
        let parts = Parts {
            descriptions: source,
            door,
            clock,
            draw: Connection::new(draw, ConnectionAudience::Compositor),
            link: SharedLink(std::sync::Arc::new(FakeModuleLink::new())),
            sink,
            ids: FakeNonceSource::new(),
            views: views.clone(),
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
        })
    }

    /// Shows `time` in the clock view and renders the window at 200 by 100.
    pub fn render(&self, time: &str) -> Result<Picture, String> {
        self.views.show("time-now", time);
        self.views.show("time-style", "mono");
        let view = self.compositor.as_subject(self.person.clone());
        view.open(OpenWindow::new(
            self.frontend.clone(),
            ActorRef(self.person.clone()),
        ))
        .map_err(|e| format!("the window does not open: {:?}", e.code()))?;
        let mut target = Target::of_kind(reference("urn:fs:kind:clock"));
        target.frontend = Some(self.frontend.clone());
        let size = Size::new(200, 100, SizeCeiling::new(4096).unwrap()).unwrap();
        view.render(target, size, LookRef(reference("urn:fs:look:default")))
            .map_err(|e| format!("the window does not render: {:?}", e.code()))
    }
}
