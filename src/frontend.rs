//! The frontend of a program, as the starter sees it: a process that is started, runs and ends. The starter is the window-less program
//! host; the frontend binary (the window) attaches to it as a client, so the starter knows no drawing and no compositor.
//!
//! Pattern: Port - two small traits, the real part behind them (the start of the frontend binary) is chosen in the composition root; the
//! rows give a fake. The starter sees the frontend only as: started, raised, asked to end, and how it ended.

use fs_core_command::FrontendName;
use fs_core_os::PrivateFolder;
use fs_core_value::ProgramName;

/// How a frontend ended. A frontend that ends with `Ok` DETACHED: the program keeps running without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FrontendExit {
    /// It ended well (the person closed it, or it detached).
    Ok,
    /// It was started wrongly (a usage error of the frontend).
    Usage,
    /// It ended because the attach contract was broken.
    Contract,
    /// It failed.
    Failed,
}

/// The start of a frontend was refused; the word is stable and goes to the person and the audit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrontendRefusal(pub &'static str);

/// A running frontend. It is polled, never waited for with a block, so a quit can always get through.
pub trait FrontendHandle: Send {
    /// How it ended, or `None` while it runs.
    fn exit(&mut self) -> Option<FrontendExit>;

    /// Asks it to show itself again (a later start of the same program).
    fn raise(&mut self);

    /// Asks it to end (the program is quit). It ends with its own exit, seen by [`FrontendHandle::exit`].
    fn stop(&mut self);
}

/// Starts the frontend of a program.
pub trait FrontendRun: Send + Sync {
    /// Starts the frontend `frontend` of `program` in its `engine` (the name of the window binary the installer's record gives; `None` is the one
    /// engine of today); `folder` is the OPENED private runtime folder of the person (the proof that it is
    /// private and ours). There is no path in this port: the starter places the attach socket and its files through the folder handle, and
    /// the child finds the runtime by its own environment and judges its own opened handle (the host's check of every attach word stays
    /// the authority).
    ///
    /// # Errors
    /// [`FrontendRefusal`] with the stable word of the cause.
    fn start(
        &self,
        program: &ProgramName,
        frontend: &FrontendName,
        engine: Option<&str>,
        folder: &PrivateFolder,
    ) -> Result<Box<dyn FrontendHandle>, FrontendRefusal>;
}
