//! The program host's side of the attach: what a frontend that attaches to this program is told and shown.
//!
//! The starter is the window-less program host: it owns the program's state and the view session, a frontend (a window binary) attaches to
//! it as a client. This is the host half of the seven attach words of `fs-connection-local`: it answers the hello from the lists the
//! composition root gives, answers `description` from the installed program package and `viewSession` from the record it holds. The data
//! words (`page`, `changes`, `watch`) answer `not-wired` until the module host forwards them.
//!
//! Pattern: Adapter - the attach contract's `AttachHost` port over the starter's own program and session; no drawing, no engine.

use std::ops::RangeInclusive;
use std::sync::{Mutex, PoisonError};

use fs_connection_local::AttachHost;
use fs_connection_local_contract::{AttachWord, described_results};
use fs_core_value::ProgramName;
use semver::Version;

/// The most bytes of the view-session record the host holds (the record is foreign-sized data: it is bounded, never cut).
pub const MAX_VIEW_SESSION_BYTES: usize = 64 * 1024;

/// The view-session record was over [`MAX_VIEW_SESSION_BYTES`]; nothing was stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewSessionTooLarge;

/// What the host supports of a frontend, given by the composition root (the starter invents no engine, theme or level).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachSupport {
    /// The engine words a frontend may name (`blinc`, ...).
    pub engines: Vec<String>,
    /// The theme words a frontend may name.
    pub themes: Vec<String>,
    /// The primitive set levels the host serves.
    pub levels: RangeInclusive<u32>,
    /// The SHA-256 digests of the capability tables the host knows for those levels; a digest that is not here is refused.
    pub tables: Vec<[u8; 32]>,
}

/// The host of one running program, as a frontend sees it.
pub struct ProgramAttachHost {
    program: String,
    version: String,
    document: Vec<u8>,
    support: AttachSupport,
    session: Mutex<Option<Vec<u8>>>,
}

impl ProgramAttachHost {
    /// A host for the program `program` at `version`, described by `document` (the bytes of its installed program file).
    #[must_use]
    pub fn new(
        program: &ProgramName,
        version: &Version,
        document: Vec<u8>,
        support: AttachSupport,
    ) -> Self {
        Self {
            program: program.to_string(),
            version: version.to_string(),
            document,
            support,
            session: Mutex::new(None),
        }
    }

    /// Sets the view-session record (the results message of `viewSession`) the host holds for this person and program.
    ///
    /// # Errors
    /// [`ViewSessionTooLarge`] for a record over [`MAX_VIEW_SESSION_BYTES`]; the record held before stays.
    pub fn set_view_session(&self, record: Vec<u8>) -> Result<(), ViewSessionTooLarge> {
        if record.len() > MAX_VIEW_SESSION_BYTES {
            return Err(ViewSessionTooLarge);
        }
        *self.session.lock().unwrap_or_else(PoisonError::into_inner) = Some(record);
        Ok(())
    }
}

impl AttachHost for ProgramAttachHost {
    fn knows_engine(&self, engine: &str) -> bool {
        self.support.engines.iter().any(|known| known == engine)
    }

    fn knows_theme(&self, theme: &str) -> bool {
        self.support.themes.iter().any(|known| known == theme)
    }

    fn serves_level(&self, level: u32) -> bool {
        self.support.levels.contains(&level)
    }

    fn knows_table(&self, digest: &[u8; 32]) -> bool {
        self.support.tables.contains(digest)
    }

    fn answer(&self, word: AttachWord, _args: &[u8]) -> Result<Vec<u8>, &'static str> {
        match word {
            AttachWord::Description => {
                described_results(&self.program, &self.version, &self.document)
                    .ok_or("description-too-large")
            }
            AttachWord::ViewSession => self
                .session
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
                .ok_or("no-view-session"),
            AttachWord::Page | AttachWord::Changes | AttachWord::Watch => Err("not-wired"),
            _ => Err("not-an-answer-word"),
        }
    }
}
