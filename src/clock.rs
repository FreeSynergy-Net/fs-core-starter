//! The clock of the starter: one reading at the start, given to the installed list.
//!
//! Pattern: Port - `Clock` is the trait, [`MonotonicClock`] the real one (the monotonic clock of the system, in milliseconds), a test
//! gives a fixed one. The installed list stamps its entry log with the reading it is given; the starter reads once and never again.

use std::path::Path;

use fs_core_module::installed::{Installed, OpenRefused};

/// A source of monotonic milliseconds.
pub trait Clock: Send + Sync {
    /// The milliseconds now.
    fn now_ms(&self) -> u64;
}

/// The monotonic clock of the system.
pub struct MonotonicClock;

impl Clock for MonotonicClock {
    fn now_ms(&self) -> u64 {
        let now = rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
        u64::try_from(now.tv_sec)
            .unwrap_or(0)
            .saturating_mul(1000)
            .saturating_add(u64::try_from(now.tv_nsec).unwrap_or(0) / 1_000_000)
    }
}

/// Opens the installed list over `root`, reading the clock once.
///
/// # Errors
/// [`OpenRefused`] of the list.
pub fn open_installed(root: &Path, clock: &dyn Clock) -> Result<Installed, OpenRefused> {
    Installed::open(root, clock.now_ms())
}
