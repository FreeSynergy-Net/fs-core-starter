//! The starter of the new core: one input in, one window or one answer out. It knows no notation itself.
//!
//! The job: take ONE input, hand it to its format, find the owner of the target, ask the module host to start
//! what is needed, hand `Render` to the compositor or `Act` to the workflow host, and write the output through the format. Nothing else. No
//! drawing crate and no engine is in its tree; the compositor is reached through its contract only.
//!
//! * [`Request`]: arguments and the name the starter was called by become the one command (the command-line format reads them).
//! * [`Starter`], [`Parts`]: the one entry; `run` gives an [`Outcome`] with an [`Exit`].
//! * [`StampSource`], [`Names`], [`ActPort`]: the three ports of what the starter does not own (the door side, the compositor's names, the
//!   workflow host).
//! * [`instance`]: the single-instance socket of a program window.
//!
//! Pattern: Facade over ports (see [`Starter`]).

#![cfg(unix)]
#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod act;
pub mod clock;
mod exit;
pub mod input;
pub mod instance;
pub mod maker;
pub mod maker_all;
pub mod maker_host;
pub mod maker_link;
pub mod package;
mod ports;
mod render;
mod starter;
pub mod unwired;

pub use clock::{Clock, MonotonicClock, open_installed};
pub use exit::{Exit, Outcome};
pub use input::Request;
pub use maker::{Maker, MakerError, Makers};
pub use maker_all::{LinkAllRefused, link_all};
pub use maker_host::{HostRefused, LinkedHost};
pub use maker_link::{LinkRefused, Linked, MakeRefused, Serves, Start, link};
pub use ports::{ActPort, AsMint, Names, StampSource};
pub use starter::{Parts, Starter, Timing};
