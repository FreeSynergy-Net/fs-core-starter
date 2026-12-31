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
    /// The engine the frontend runs in (the name of its window binary); `None` is the one engine of today.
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

/// Why the record gives no program: one closed word of the installer (`not-installed`, `program-refused`, `program-missing`,
/// `program-mismatch`, `frontend-refused`, `frontend-missing`, `record-unreadable`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramRefusal(pub String);

impl ProgramRefusal {
    /// The word that says a program is not installed at all.
    pub const NOT_INSTALLED: &'static str = "not-installed";
}

/// The read of the installer's record.
pub trait InstalledPrograms: Send + Sync {
    /// The installed program `program`.
    ///
    /// # Errors
    /// [`ProgramRefusal`] with the installer's word; a refusal carries no facts.
    fn program(&self, program: &ProgramName) -> Result<InstalledProgram, ProgramRefusal>;
}
