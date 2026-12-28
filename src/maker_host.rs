//! The host of the linked modules: it links them, checks the level of each with the host's own handshake and keeps the connections.
//!
//! Pattern: Facade over [`link_all`] and the module host's `handshake` - one call starts the set, one call stops it. A module whose level
//! is refused stops the whole set (nothing half-started is kept); the connections end when the host is stopped or dropped.

use std::path::PathBuf;
use std::thread::JoinHandle;

use fs_core_connector::frame::FrameError;
use fs_core_connector::{Audit, Checker, Client};
use fs_core_module::run::{Connected, EnsureError, Levels, Mint, handshake};
use fs_core_os::Link;
use fs_core_value::{CheckedName, ModuleName};

use crate::maker_all::{LinkAllRefused, link_all};
use crate::maker_link::Serves;

/// Why the linked modules could not be started.
#[derive(Debug)]
#[non_exhaustive]
pub enum HostRefused {
    /// The set could not be made (no order, or a module declined).
    Link(LinkAllRefused),
    /// The handshake of this module was refused (level too old or too new, no stamp, a bad answer).
    Handshake {
        /// The module whose handshake failed.
        name: ModuleName,
        /// Why.
        why: EnsureError,
    },
}

struct Held {
    name: ModuleName,
    connected: Connected<Link>,
    served: JoinHandle<Result<(), FrameError>>,
}

/// The linked modules of a program, started and connected.
pub struct LinkedHost {
    held: Vec<Held>,
}

impl LinkedHost {
    /// Link every module of `makers` (each after what it needs) and say `hello` to each with `mint` and `levels`.
    ///
    /// # Errors
    /// [`HostRefused`]; nothing stays running when it fails.
    pub fn start<V: 'static, C>(
        makers: Vec<Box<dyn Serves<V>>>,
        folder: &dyn Fn(&ModuleName) -> PathBuf,
        checker: &dyn Fn() -> C,
        audit: &dyn Fn() -> Box<dyn Audit + Send>,
        mint: &dyn Mint,
        levels: Levels,
    ) -> Result<Self, HostRefused>
    where
        C: Checker<Verified = V> + Send + 'static,
    {
        let linked = link_all(makers, folder, checker, audit).map_err(HostRefused::Link)?;
        let mut held = Vec::with_capacity(linked.len());
        for (name, one) in linked {
            let connected =
                handshake(one.link, &name, mint, levels).map_err(|why| HostRefused::Handshake {
                    name: name.clone(),
                    why,
                })?;
            held.push(Held {
                name,
                connected,
                served: one.served,
            });
        }
        Ok(Self { held })
    }

    /// The names of the modules, in the order they were made.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.held.iter().map(|h| h.name.as_str()).collect()
    }

    /// The level a module said at its `hello`.
    #[must_use]
    pub fn level(&self, name: &ModuleName) -> Option<u32> {
        self.held
            .iter()
            .find(|h| &h.name == name)
            .map(|h| h.connected.level)
    }

    /// The connection to a module, to call it.
    pub fn client(&mut self, name: &ModuleName) -> Option<&mut Client<Link>> {
        self.held
            .iter_mut()
            .find(|h| &h.name == name)
            .map(|h| &mut h.connected.client)
    }

    /// End every connection and wait for every serving thread; the result is how many loops ended cleanly and how many not.
    #[must_use]
    pub fn stop(self) -> (usize, usize) {
        let mut threads = Vec::with_capacity(self.held.len());
        for held in self.held {
            drop(held.connected);
            threads.push(held.served);
        }
        let mut clean = 0;
        let mut broken = 0;
        for thread in threads {
            match thread.join() {
                Ok(Ok(())) => clean += 1,
                _ => broken += 1,
            }
        }
        (clean, broken)
    }
}
