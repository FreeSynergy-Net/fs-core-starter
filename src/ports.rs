//! The ports of the starter: what it asks of others and does not own.
//!
//! Pattern: Port - three small traits, each with the real part behind it chosen in one place (the composition root). The starter holds
//! no door, no workflow host and no naming scheme of the compositor.

use fs_core_command::{Command, CommandAnswer, FrontendName};
use fs_core_compositor_contract::{ActorRef, FrontendRef, Target};
use fs_core_connector::Signed;
use fs_core_module::run::Mint;
use fs_core_value::{ModuleName, ProgramName};

/// Where the stamps and the actor come from. The real one is the door client of `fs-core-door` (the starter never mints: it carries what
/// the door gave); a test gives a fake.
pub trait StampSource: Send + Sync {
    /// The stamp for the connection `connection` to the module `module`; `None` when the door gives none.
    fn for_module(&self, connection: &[u8; 16], module: &ModuleName) -> Option<Signed>;

    /// The stamp that travels with an act; `None` when the door gives none.
    fn for_act(&self) -> Option<Signed>;

    /// The person who started this, as the compositor names them; it equals the subject of the delegated stamp the engine view holds.
    /// `None` when the door names nobody.
    fn actor(&self) -> Option<ActorRef>;
}

/// The names of the compositor's world for a program and its frontend: the starter knows only the program's name and the frontend's
/// name, never how the display writes a reference to them.
pub trait Names: Send + Sync {
    /// The reference to the frontend `frontend` of the program `program`; `None` when the compositor's world has no such name.
    fn frontend(&self, program: &ProgramName, frontend: &FrontendName) -> Option<FrontendRef>;

    /// The link target that opens the frontend `frontend` of the program `program` in the compositor that already runs.
    fn target(&self, program: &ProgramName, frontend: &FrontendName) -> Option<Target>;
}

/// The workflow host, as far as the starter needs it: it does an act and answers.
pub trait ActPort: Send + Sync {
    /// Does `command` for the holder of `stamp`. A refusal is an answer (`CommandAnswer::Refused`), never a panic.
    fn act(&self, command: &Command, stamp: &Signed) -> CommandAnswer;
}

/// Lends a [`StampSource`] to the module host as its [`Mint`].
pub struct AsMint<'a>(pub &'a dyn StampSource);

impl Mint for AsMint<'_> {
    fn mint(&self, connection: &[u8; 16], module: &ModuleName) -> Option<Signed> {
        self.0.for_module(connection, module)
    }
}
