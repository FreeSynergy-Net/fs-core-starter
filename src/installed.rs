//! What the starter knows of an installed program: the record the installer keeps, never the program file itself.
//!
//! Pattern: Port owned by the starter - the installer is the one reader of the program file and of the frontend files; it keeps what it
//! read in its record (frontends with their engine, the modules the program needs) and the composition root hands the starter an
//! implementation over that record. A refusal is one closed word and carries no facts: a record that was not read fully never starts.

use fs_core_command::FrontendName;
use fs_core_value::{ModuleName, ProgramName};

/// One frontend of an installed program, as the record keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledFrontend {
    /// The name of the frontend.
    pub name: FrontendName,
    /// Whether it is the one a start without a frontend name takes.
    pub start: bool,
    /// The engine the frontend runs in, by NAME (`blinc`): the window binary is `fs-engine-<name>-window` by one fixed rule; `None` is the one
    /// engine of today (`blinc`).
    pub engine: Option<String>,
}

/// An installed program, as the installer's record tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledProgram {
    /// Its frontends, in the order of the program file.
    pub frontends: Vec<InstalledFrontend>,
    /// The modules it needs, started before the frontend.
    pub needs: Vec<ModuleName>,
}

impl InstalledProgram {
    /// The frontend a start takes: the named one, or the one marked to start.
    #[must_use]
    pub fn frontend(&self, wanted: Option<&FrontendName>) -> Option<&InstalledFrontend> {
        match wanted {
            Some(name) => self
                .frontends
                .iter()
                .find(|frontend| frontend.name == *name),
            None => self.frontends.iter().find(|frontend| frontend.start),
        }
    }
}

/// Why the record gives no program: the closed words of the installer. A refusal carries no facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProgramRefusal {
    /// The program is not installed at all.
    NotInstalled,
    /// The program file was refused when the installer read it.
    ProgramRefused,
    /// The program file is gone.
    ProgramMissing,
    /// The program file is not the one the installer recorded (its hash differs).
    ProgramMismatch,
    /// A frontend file was refused when the installer read it.
    FrontendRefused,
    /// A frontend file is gone.
    FrontendMissing,
    /// The record could not be read (also every word of the installer that this starter does not know).
    RecordUnreadable,
}

impl ProgramRefusal {
    /// The installer's word of this refusal.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::NotInstalled => "not-installed",
            Self::ProgramRefused => "program-refused",
            Self::ProgramMissing => "program-missing",
            Self::ProgramMismatch => "program-mismatch",
            Self::FrontendRefused => "frontend-refused",
            Self::FrontendMissing => "frontend-missing",
            Self::RecordUnreadable => "record-unreadable",
        }
    }

    /// The refusal of an installer's word; a word that is not one of the seven is `RecordUnreadable` (never a free text on the screen).
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        [
            Self::NotInstalled,
            Self::ProgramRefused,
            Self::ProgramMissing,
            Self::ProgramMismatch,
            Self::FrontendRefused,
            Self::FrontendMissing,
            Self::RecordUnreadable,
        ]
        .into_iter()
        .find(|refusal| refusal.word() == word)
        .unwrap_or(Self::RecordUnreadable)
    }
}

/// The read of the installer's record.
pub trait InstalledPrograms: Send + Sync {
    /// The installed program `program`.
    ///
    /// # Errors
    /// [`ProgramRefusal`] with the installer's word; a refusal carries no facts.
    fn program(&self, program: &ProgramName) -> Result<InstalledProgram, ProgramRefusal>;
}
