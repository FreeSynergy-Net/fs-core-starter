//! The window with a menu and a status line on the real path: the real compositor (its ports are the fakes of the display kit) draws
//! through the real engine `fs-engine-blinc`. The description is the menu fixture of the compositor (a `File` line with the lines
//! `Open` and `Delete`) and a `status-line` place bound to the views `status-text` and `status-problem`. The engine here wraps the real
//! one in a recorder that keeps the last scene (for the geometry of the entries) and the last picture, because a press changes the
//! window and the compositor hands the new picture only to the engine.
//!
//! Pattern: Fixture builder - one window per variant, scripted inputs (press, key, escape), the last picture read back from the recorder.

use fs_core_compositor::compose::ComposeSettings;
use fs_core_compositor::description::{KnownBlocks, Name, ReadLimits, read_description};
use fs_core_compositor::windows::{
    Compositor, CompositorLimits, Connection, InputOutcome, Parts, PortSet, Views,
};
use fs_core_compositor_contract::{ActorRef, Engine, FrontendRef, OpenWindow, WindowRef};
use fs_core_compositor_kit::{
    FakeActionSink, FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource,
    RecordingDraw, SharedLink,
};
use fs_core_compositor_sources::Caller;
use fs_core_engine_contract::{
    BlockName, CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    Gesture, KeyName, Node, Point, RawInput, SceneEvent, SceneRefusal, SlotName, SlotValue,
    TrustedEvent,
};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_engine_blinc::{BlincEngine, BlincRaster};
use std::sync::{Arc, Mutex};

use crate::runner::menu_window_text::Variant;
use crate::runner::menu_window_text::description;

/// What the recorder kept of the last draw.
#[derive(Default)]
pub struct Last {
    /// The scene of the last draw.
    pub root: Option<Node>,
    /// The picture bytes of the last draw.
    pub bytes: Vec<u8>,
}

/// The real engine and a note of its last scene and picture.
#[derive(Clone)]
pub struct Recorder {
    /// The real engine.
    pub inner: Arc<BlincEngine<BlincRaster>>,
    /// The note of the last draw.
    pub last: Arc<Mutex<Last>>,
}

impl EngineDraw for Recorder {
    fn capabilities(&self) -> EngineCapabilities {
        self.inner.capabilities()
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let root = scene.scene().root.clone();
        let frame = self.inner.draw(target, scene)?;
        *self.last.lock().expect("the note lock") = Last {
            root: Some(root),
            bytes: frame.bytes.clone(),
        };
        Ok(frame)
    }

    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.inner.deliver_client(target)
    }

    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        self.inner.deliver_trusted(target, audience)
    }

    fn forget(&self, target: DrawTarget) {
        self.inner.forget(target);
    }
}

/// The views of the window: the status text is always there, the problem view shows a text only while the problem holds.
struct StatusViews(bool);

impl Views for StatusViews {
    fn text(&self, _caller: &Caller, view: &Name) -> Option<String> {
        match view.as_str() {
            "status-text" => Some("Disk space is low".to_owned()),
            "status-problem" => self.0.then(|| "low".to_owned()),
            _ => None,
        }
    }
}

type Ports = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    Connection<RecordingDraw<Recorder>>,
    SharedLink,
    FakeActionSink,
    FakeNonceSource,
    StatusViews,
>;

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

/// One open window over the real compositor and the real engine.
pub struct MenuWindow {
    compositor: Compositor<Ports>,
    last: Arc<Mutex<Last>>,
    person: PersonRef,
    window: WindowRef,
}

impl MenuWindow {
    /// Opens the window of `variant`.
    pub fn open(variant: Variant) -> Result<Self, String> {
        let known = KnownBlocks::from_names(["app-window", "text", "status-line"])
            .map_err(|e| format!("{e:?}"))?;
        let text = description(variant);
        let described = read_description(&text, &known, ReadLimits::default())
            .map_err(|e| format!("the description is refused: {e:?}"))?;
        let frontend = FrontendRef(reference("urn:fs:frontend:menu-window:1"));
        let source = FakeDescriptionSource::new().with(frontend.clone(), described);
        let last = Arc::new(Mutex::new(Last::default()));
        let engine = Recorder {
            inner: Arc::new(BlincEngine::new(BlincRaster)),
            last: last.clone(),
        };
        let blocks = variant
            .blocks
            .iter()
            .map(|b| BlockName::parse(b).expect("a block name"))
            .collect();
        let parts = Parts {
            descriptions: source,
            door: FakeDoor::new(),
            clock: FakeClock::new(),
            draw: Connection::new(
                RecordingDraw::new(engine, blocks),
                ConnectionAudience::Compositor,
            ),
            link: SharedLink(Arc::new(FakeModuleLink::new())),
            sink: FakeActionSink::new(),
            ids: FakeNonceSource::new(),
            views: StatusViews(variant.problem),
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
        let window = compositor
            .as_subject(person.clone())
            .open(OpenWindow::new(frontend, ActorRef(person.clone())))
            .map_err(|e| format!("the window does not open: {:?}", e.code()))?;
        Ok(Self {
            compositor,
            last,
            person,
            window,
        })
    }

    /// The bytes of the last picture the engine drew for this window.
    pub fn picture(&self) -> Vec<u8> {
        self.last.lock().expect("the note lock").bytes.clone()
    }

    /// The press on the centre of the entry with the words `label` in the last scene.
    pub fn press(&self, label: &str) -> Result<InputOutcome, String> {
        let node = self
            .entry(label)
            .ok_or_else(|| format!("no entry {label} in the scene"))?;
        let g = node.geometry;
        let x = g.x() + i32::try_from(g.width() / 2).unwrap_or(0);
        let y = g.y() + i32::try_from(g.height() / 2).unwrap_or(0);
        self.input(RawInput {
            position: Some(Point { x, y }),
            gesture: Gesture::Press(Point { x, y }),
        })
    }

    /// One key (`ctrl-o`, `escape`), no repeat.
    pub fn key(&self, word: &str) -> Result<InputOutcome, String> {
        let key = KeyName::parse(word).map_err(|e| format!("{e:?}"))?;
        self.input(RawInput {
            position: None,
            gesture: Gesture::Key { key, repeat: false },
        })
    }

    /// The words of every entry node of the last scene, in order.
    pub fn labels(&self) -> Vec<String> {
        let mut all = Vec::new();
        if let Some(root) = &self.last.lock().expect("the note lock").root {
            collect(root, &mut all);
        }
        all.iter().filter_map(label_of).collect()
    }

    fn input(&self, raw: RawInput) -> Result<InputOutcome, String> {
        self.compositor
            .as_subject(self.person.clone())
            .input(self.window, raw)
            .map_err(|e| format!("the input is refused: {:?}", e.code()))
    }

    fn entry(&self, label: &str) -> Option<Node> {
        let mut all = Vec::new();
        collect(
            self.last.lock().expect("the note lock").root.as_ref()?,
            &mut all,
        );
        all.into_iter()
            .find(|n| label_of(n).as_deref() == Some(label))
    }
}

/// Every node that is an entry (`menu-entry`, or the fallback `item`), clones, in tree order.
pub fn collect(node: &Node, found: &mut Vec<Node>) {
    if matches!(node.block.as_str(), "menu-entry" | "item") {
        found.push(node.clone());
    }
    for child in &node.children {
        collect(child, found);
    }
}

pub fn label_of(node: &Node) -> Option<String> {
    let wanted = SlotName::parse("label").ok()?;
    match node
        .slots
        .iter()
        .find(|s| s.name == wanted)
        .map(|s| &s.value)
    {
        Some(SlotValue::Text(t)) => Some(t.as_str().to_owned()),
        _ => None,
    }
}
