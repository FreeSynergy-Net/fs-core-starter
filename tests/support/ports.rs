//! The fakes of the starter's ports: the door side, the compositor's names, the workflow host and a recording view of the fake compositor.
//!
//! Pattern: Test Double - each one scripted by the row; the recording view counts the words the starter used.

#![allow(dead_code)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use fs_core_command::FrontendName;
use fs_core_command::{Command, CommandAnswer, encode};
use fs_core_compositor_contract::{
    ActorRef, Closed, Engine, EngineRefusal, EngineStatus, EventBatch, EventCursor, FrontendRef,
    LookRef, OpenWindow, Picture, Size, Target, WindowRef,
};
use fs_core_compositor_kit::FakeEngine;
use fs_core_connector::Signed;
use fs_core_starter::{ActPort, Names, StampSource};
use fs_core_value::ModuleName;
use fs_core_value::{PartyKind, PersonRef, ProgramName, Reference};

pub fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

pub fn person() -> PersonRef {
    PersonRef {
        id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
        kind: PartyKind::Person,
        frozen_copy: None,
    }
}

/// The door side: the id of the connection is the stamp; an act carries a fixed stamp, or none.
pub struct FakeDoor {
    pub act_stamp: bool,
}

impl StampSource for FakeDoor {
    fn for_module(&self, connection: &[u8; 16], _: &ModuleName) -> Option<Signed> {
        Some(Signed {
            bytes: connection.to_vec(),
            signature: [0; 64],
        })
    }

    fn for_act(&self) -> Option<Signed> {
        self.act_stamp.then(|| Signed {
            bytes: vec![7; 16],
            signature: [0; 64],
        })
    }

    fn actor(&self) -> Option<ActorRef> {
        Some(ActorRef(person()))
    }
}

pub struct FakeNames;

impl Names for FakeNames {
    fn frontend(&self, program: &ProgramName, frontend: &FrontendName) -> Option<FrontendRef> {
        Some(FrontendRef(reference(&format!(
            "urn:fs:frontend:{program}:{frontend}"
        ))))
    }

    fn target(&self, program: &ProgramName, frontend: &FrontendName) -> Option<Target> {
        let reference_of = self.frontend(program, frontend)?;
        Some(Target {
            kind: reference_of.0.clone(),
            record: None,
            frontend: Some(reference_of),
            program: Some(reference(&format!("urn:fs:program:{program}"))),
        })
    }
}

/// The workflow host: records the canonical bytes of every command it was given and answers as scripted.
pub struct FakeActs {
    pub seen: Mutex<Vec<Vec<u8>>>,
    pub answer: CommandAnswer,
}

impl ActPort for FakeActs {
    fn act(&self, command: &Command, _: &Signed) -> CommandAnswer {
        self.seen.lock().unwrap().push(encode(command).unwrap());
        self.answer.clone()
    }
}

/// The fake compositor, as the view of the delegated stamp of the person, counting the words the starter used.
pub struct Recording {
    pub view: fs_core_compositor_kit::FakeView,
    pub opens: AtomicU32,
    pub targets: AtomicU32,
    pub raises: AtomicU32,
}

impl Recording {
    pub fn new(engine: &FakeEngine) -> Self {
        Self {
            view: engine.as_subject(person()),
            opens: AtomicU32::new(0),
            targets: AtomicU32::new(0),
            raises: AtomicU32::new(0),
        }
    }

    pub fn count(counter: &AtomicU32) -> u32 {
        counter.load(Ordering::SeqCst)
    }
}

impl Engine for Recording {
    fn open(&self, request: OpenWindow) -> Result<WindowRef, EngineRefusal> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        self.view.open(request)
    }

    fn open_target(
        &self,
        window: Option<WindowRef>,
        target: Target,
    ) -> Result<WindowRef, EngineRefusal> {
        self.targets.fetch_add(1, Ordering::SeqCst);
        self.view.open_target(window, target)
    }

    fn render(&self, target: Target, size: Size, look: LookRef) -> Result<Picture, EngineRefusal> {
        self.view.render(target, size, look)
    }

    fn raise(&self, window: WindowRef) -> Result<(), EngineRefusal> {
        self.raises.fetch_add(1, Ordering::SeqCst);
        self.view.raise(window)
    }

    fn close(&self, window: WindowRef) -> Result<Closed, EngineRefusal> {
        self.view.close(window)
    }

    fn status(&self) -> EngineStatus {
        self.view.status()
    }

    fn events(&self, since: EventCursor) -> Result<EventBatch, EngineRefusal> {
        self.view.events(since)
    }
}
