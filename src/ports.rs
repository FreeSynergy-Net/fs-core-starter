//! The ports of the starter: what it asks of others and does not own.
//!
//! Pattern: Port - two small traits, each with the real part behind it chosen in one place (the composition root). The starter holds
//! no door and no workflow host (the frontend is the port of `frontend`).

use fs_connection_local::Signed;
use fs_core_command::{Command, CommandAnswer};
use fs_core_module::run::Mint;
use fs_core_value::{ModuleName, PersonRef};

/// Where the stamps come from. The real one is the door client of `fs-module-door` (the starter never mints: it carries what
/// the door gave); a test gives a fake.
pub trait StampSource: Send + Sync {
    /// The stamp for the connection `connection` to the module `module`; `None` when the door gives none.
    fn for_module(&self, connection: &[u8; 16], module: &ModuleName) -> Option<Signed>;

    /// The stamp that travels with an act; `None` when the door gives none.
    fn for_act(&self) -> Option<Signed>;

    /// The person who started this, as the door names them; `None` when the door names nobody. A frontend is never started for nobody.
    fn actor(&self) -> Option<PersonRef>;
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
