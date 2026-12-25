//! The ports of the binary at present: nothing is wired to the door, the compositor or the workflow host yet.
//!
//! Pattern: Null Object - every port answers "not available" in the way its contract allows, so the real parts (reading the input, finding
//! the package, starting the modules) run and everything behind a missing part is refused with a code, never faked.

use fs_core_command::{CodeWord, Command, CommandAnswer, FrontendName, Refusal, RefusalCode};
use fs_core_compositor_contract::{
    ActorRef, Closed, Engine, EngineCode, EngineReadiness, EngineRefusal, EngineStatus, EventBatch,
    EventCursor, FrontendRef, LookRef, OpenWindow, Picture, Size, Target, WindowRef, refuse,
};
use fs_core_connector::Signed;
use fs_core_value::{ModuleName, ProgramName};

use crate::ports::{ActPort, Names, StampSource};

/// The code of a refusal by a part that is not connected.
pub const NOT_WIRED: &str = "not-wired";

/// The door is not wired: it gives no stamp and names nobody.
pub struct NoDoor;

impl StampSource for NoDoor {
    fn for_module(&self, _: &[u8; 16], _: &ModuleName) -> Option<Signed> {
        None
    }

    fn for_act(&self) -> Option<Signed> {
        None
    }

    fn actor(&self) -> Option<ActorRef> {
        None
    }
}

/// The compositor's world has no names yet.
pub struct NoNames;

impl Names for NoNames {
    fn frontend(&self, _: &ProgramName, _: &FrontendName) -> Option<FrontendRef> {
        None
    }

    fn target(&self, _: &ProgramName, _: &FrontendName) -> Option<Target> {
        None
    }
}

/// The workflow host is not wired: every act is refused with `not-wired`.
pub struct NoWorkflowHost;

impl ActPort for NoWorkflowHost {
    fn act(&self, _: &Command, _: &Signed) -> CommandAnswer {
        CommandAnswer::Refused(Refusal {
            code: RefusalCode::Door(CodeWord::parse(NOT_WIRED).expect("a kebab door code")),
            detail: None,
        })
    }
}

/// The compositor is not wired: every word answers `not-ready`.
pub struct NoCompositor;

impl Engine for NoCompositor {
    fn open(&self, _: OpenWindow) -> Result<WindowRef, EngineRefusal> {
        Err(refuse(EngineCode::NotReady))
    }

    fn open_target(&self, _: Option<WindowRef>, _: Target) -> Result<WindowRef, EngineRefusal> {
        Err(refuse(EngineCode::NotReady))
    }

    fn render(&self, _: Target, _: Size, _: LookRef) -> Result<Picture, EngineRefusal> {
        Err(refuse(EngineCode::NotReady))
    }

    fn raise(&self, _: WindowRef) -> Result<(), EngineRefusal> {
        Err(refuse(EngineCode::NotReady))
    }

    fn close(&self, _: WindowRef) -> Result<Closed, EngineRefusal> {
        Err(refuse(EngineCode::NotReady))
    }

    fn status(&self) -> EngineStatus {
        EngineStatus {
            readiness: EngineReadiness::Starting,
            engines: Vec::new(),
            windows: Vec::new(),
        }
    }

    fn events(&self, _: EventCursor) -> Result<EventBatch, EngineRefusal> {
        Err(refuse(EngineCode::NotReady))
    }
}
