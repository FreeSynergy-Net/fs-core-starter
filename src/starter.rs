//! The starter: one input in, one outcome out.
//!
//! Pattern: Facade - the starter decides nothing about words, rights or looks. It hands the input to its format, finds the owner of the
//! target, asks the module host to start what is needed, hands `Render` to the compositor and `Act` to the workflow host, and writes the
//! answer through the format. Everything it uses is a port, given once.

use std::os::fd::OwnedFd;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use fs_core_command::{CommandAnswer, Mode, Refusal};
use fs_core_compositor_contract::Engine;
use fs_core_format_command_line::answer_lines;
use fs_core_module::run::ModuleHost;
use fs_core_value::ProgramName;

use crate::exit::{Exit, Outcome};
use crate::input::Request;
use crate::package::PackageFault;
use crate::ports::{ActPort, Names, StampSource};

/// The waits of the starter, as data the composition root may change.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// The pause between two looks at the events of the window and at the hand-overs of later starts.
    pub poll: Duration,
    /// The bound of one read or write on the instance socket.
    pub instance: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            poll: Duration::from_millis(50),
            instance: Duration::from_secs(2),
        }
    }
}

/// What the starter is given, once.
pub struct Parts<'a> {
    /// The module host, over the install folder.
    pub modules: ModuleHost,
    /// The compositor, as the view of the delegated stamp of the person.
    pub engine: &'a dyn Engine,
    /// The workflow host.
    pub acts: &'a dyn ActPort,
    /// The door side: stamps and the actor.
    pub stamps: &'a dyn StampSource,
    /// The names of the compositor's world.
    pub names: &'a dyn Names,
    /// The private runtime folder of this person (absolute).
    pub runtime: &'a Path,
    /// The waits.
    pub timing: Timing,
}

/// The starter. It can run several requests at once: the list of opened programs sits behind a lock.
pub struct Starter<'a> {
    pub(crate) modules: ModuleHost,
    pub(crate) engine: &'a dyn Engine,
    pub(crate) acts: &'a dyn ActPort,
    pub(crate) stamps: &'a dyn StampSource,
    pub(crate) names: &'a dyn Names,
    pub(crate) runtime: &'a Path,
    pub(crate) timing: Timing,
    pub(crate) opened: Mutex<Vec<ProgramName>>,
    pub(crate) root: OnceLock<Result<OwnedFd, PackageFault>>,
}

/// The outcome of a refusal: its lines written through the format, and the exit by the owner of its code.
pub(crate) fn refused(refusal: Refusal) -> Outcome {
    let exit = Exit::of_refusal(&refusal.code);
    Outcome {
        exit,
        lines: answer_lines(&CommandAnswer::Refused(refusal)),
    }
}

impl<'a> Starter<'a> {
    /// A starter over `parts`.
    #[must_use]
    pub fn new(parts: Parts<'a>) -> Self {
        Self {
            modules: parts.modules,
            engine: parts.engine,
            acts: parts.acts,
            stamps: parts.stamps,
            names: parts.names,
            runtime: parts.runtime,
            timing: parts.timing,
            opened: Mutex::new(Vec::new()),
            root: OnceLock::new(),
        }
    }

    /// Runs one request to its end: an act answers at once, a program command returns when its window has ended.
    #[must_use]
    pub fn run(&self, request: &Request) -> Outcome {
        match request.command().mode() {
            Mode::Act => self.act(request),
            _ => self.render(request),
        }
    }
}
