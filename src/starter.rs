//! The starter: one input in, one outcome out.
//!
//! Pattern: Facade - the starter decides nothing about words, rights or looks. It hands the input to its format, finds the owner of the
//! target, asks the module host to start what is needed, hands `Render` to the program's frontend and `Act` to the workflow host, and writes the
//! answer through the format. Everything it uses is a port, given once.

use std::path::Path;
use std::time::Duration;

use fs_core_command::{CommandAnswer, Mode, Refusal};
use fs_core_format_command_line::answer_lines;
use fs_core_module::run::ModuleHost;
use fs_core_os::OsNode;

use crate::exit::{Exit, Outcome};
use crate::frontend::FrontendRun;
use crate::input::Request;
use crate::installed::InstalledPrograms;
use crate::ports::{ActPort, StampSource};

/// The waits of the starter, as data the composition root may change.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// The pause between two looks at the frontend and at the hand-overs of later starts.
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
    /// The node this starter runs on: the ONE node that judges the runtime folder (the claim and the frontend start) and the module host.
    pub node: &'static dyn OsNode,
    /// The module host, over the install folder.
    pub modules: ModuleHost,
    /// The record of the installer: the installed programs (frontends with their engine, the modules they need).
    pub programs: &'a dyn InstalledPrograms,
    /// The start of the frontend (the window binary that attaches to this host).
    pub frontends: &'a dyn FrontendRun,
    /// The workflow host.
    pub acts: &'a dyn ActPort,
    /// The door side: the stamps.
    pub stamps: &'a dyn StampSource,
    /// The private runtime folder of this person (absolute).
    pub runtime: &'a Path,
    /// The waits.
    pub timing: Timing,
}

/// The starter. It can run several requests at once.
pub struct Starter<'a> {
    pub(crate) node: &'static dyn OsNode,
    pub(crate) modules: ModuleHost,
    pub(crate) programs: &'a dyn InstalledPrograms,
    pub(crate) frontends: &'a dyn FrontendRun,
    pub(crate) acts: &'a dyn ActPort,
    pub(crate) stamps: &'a dyn StampSource,
    pub(crate) runtime: &'a Path,
    pub(crate) timing: Timing,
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
            node: parts.node,
            modules: parts.modules,
            programs: parts.programs,
            frontends: parts.frontends,
            acts: parts.acts,
            stamps: parts.stamps,
            runtime: parts.runtime,
            timing: parts.timing,
        }
    }

    /// Runs one request to its end: an act answers at once, a program command returns when its frontend has ended.
    #[must_use]
    pub fn run(&self, request: &Request) -> Outcome {
        match request.command().mode() {
            Mode::Act => self.act(request),
            _ => self.render(request),
        }
    }
}
