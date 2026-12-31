//! The starter of the new core: one input in, one window or one answer out. It knows no notation itself.
//!
//! The job: take ONE input, hand it to its format, find the owner of the target, ask the module host to start
//! what is needed, hand `Render` to the frontend or `Act` to the workflow host, and write the output through the format. Nothing else. No
//! drawing crate, no engine and no compositor is in its tree: the frontend binary (the window) attaches to the starter as a client.
//!
//! * [`Request`]: arguments and the name the starter was called by become the one command (the command-line format reads them).
//! * [`Starter`], [`Parts`]: the one entry; `run` gives an [`Outcome`] with an [`Exit`].
//! * [`StampSource`], [`ActPort`], [`FrontendRun`]: the ports of what the starter does not own (the door side, the workflow host, the
//!   frontend binary).
//! * [`instance`]: the single-instance socket of a program window.
//!
//! Pattern: Facade over ports (see [`Starter`]).

#![cfg(unix)]
#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod act;
pub mod attach_host;
pub mod clock;
mod exit;
pub mod frontend;
mod hold;
pub mod input;
pub mod installed;
pub mod instance;
mod ports;
mod render;
pub mod spawn_frontend;
mod starter;
pub mod unwired;

pub use attach_host::{
    AttachSupport, MAX_VIEW_SESSION_BYTES, ProgramAttachHost, ViewSessionTooLarge,
};
pub use clock::{Clock, MonotonicClock, open_installed};
pub use exit::{Exit, Outcome};
pub use frontend::{FrontendExit, FrontendHandle, FrontendRefusal, FrontendRun};
pub use input::Request;
pub use installed::{InstalledFrontend, InstalledProgram, InstalledPrograms, ProgramRefusal};
pub use ports::{ActPort, AsMint, StampSource};
pub use spawn_frontend::{DEFAULT_ENGINE, SpawnFrontend, WINDOW_BINARY};
pub use starter::{Parts, Starter, Timing};
