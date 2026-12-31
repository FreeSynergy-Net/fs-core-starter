//! The ports of the binary at present: nothing is wired to the door, the frontend or the workflow host yet.
//!
//! Pattern: Null Object - every port answers "not available" in the way its contract allows, so the real parts (reading the input, finding
//! the package, starting the modules) run and everything behind a missing part is refused with a code, never faked.

use fs_connection_local::Signed;
use fs_core_command::{CodeWord, Command, CommandAnswer, FrontendName, Refusal, RefusalCode};
use fs_core_value::{ModuleName, PersonRef, ProgramName};

use crate::frontend::{FrontendHandle, FrontendRefusal, FrontendRun};
use crate::installed::{InstalledProgram, InstalledPrograms, ProgramRefusal};
use crate::ports::{ActPort, StampSource};

/// The code of a refusal by a part that is not connected.
pub const NOT_WIRED: &str = "not-wired";

/// The door is not wired: it gives no stamp.
pub struct NoDoor;

impl StampSource for NoDoor {
    fn for_module(&self, _: &[u8; 16], _: &ModuleName) -> Option<Signed> {
        None
    }

    fn for_act(&self) -> Option<Signed> {
        None
    }

    fn actor(&self) -> Option<PersonRef> {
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

/// The frontend is not wired: no frontend starts, the refusal is `not-wired`.
pub struct NoFrontend;

impl FrontendRun for NoFrontend {
    fn start(
        &self,
        _: &ProgramName,
        _: &FrontendName,
        _: Option<&str>,
        _: &fs_core_os::PrivateFolder,
    ) -> Result<Box<dyn FrontendHandle>, FrontendRefusal> {
        Err(FrontendRefusal(NOT_WIRED))
    }
}

/// The record of the installer is not wired: no program is known, the refusal is `record-unreadable`.
pub struct NoInstalled;

impl InstalledPrograms for NoInstalled {
    fn program(&self, _: &ProgramName) -> Result<InstalledProgram, ProgramRefusal> {
        Err(ProgramRefusal::RecordUnreadable)
    }
}
