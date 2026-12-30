//! The exit codes of the starter and what an outcome is.
//!
//! Pattern: Value Object - a closed set of exits, each with one stable code; the one `match` that maps a refusal or a frontend exit to an
//! exit lives here.

use fs_core_command::RefusalCode;

use crate::frontend::FrontendExit;

/// How a start ended. The codes are stable; a script may read them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Exit {
    /// Done: the act answered, or the frontend was closed by the person.
    Ok,
    /// Something failed that is none of the cases below.
    Failed,
    /// The format refused the syntax (`<format>-syntax`).
    Usage,
    /// The word registry does not know the word (`word-unknown`).
    WordUnknown,
    /// The door refused (its own code).
    Forbidden,
    /// The program is not installed.
    NotInstalled,
    /// A module the program needs cannot be started.
    ModuleFailed,
    /// The frontend ended because the contract was broken.
    Contract,
}

impl Exit {
    /// The process exit code.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Ok => 0,
            Self::Failed => 1,
            Self::Usage => 2,
            Self::WordUnknown => 3,
            Self::Forbidden => 4,
            Self::NotInstalled => 5,
            Self::ModuleFailed => 6,
            Self::Contract => 7,
        }
    }

    /// The exit of a refusal: by the owner of its code. `not-wired` (a part that is not connected) is a failure of this start, not a refusal
    /// by the door.
    #[must_use]
    pub fn of_refusal(code: &RefusalCode) -> Self {
        match code {
            RefusalCode::FormatSyntax(_) => Self::Usage,
            RefusalCode::WordUnknown => Self::WordUnknown,
            RefusalCode::Door(code) if code.as_str() == crate::unwired::NOT_WIRED => Self::Failed,
            _ => Self::Forbidden,
        }
    }

    /// The exit of a frontend that ended.
    #[must_use]
    pub fn of_frontend(exit: FrontendExit) -> Self {
        match exit {
            FrontendExit::Ok => Self::Ok,
            FrontendExit::Usage => Self::Usage,
            FrontendExit::Contract => Self::Contract,
            _ => Self::Failed,
        }
    }
}

/// What a start gives back: the exit and the lines to print (the answer, or the refusal).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// How it ended.
    pub exit: Exit,
    /// The lines for the person or the script, in order.
    pub lines: Vec<String>,
}

impl Outcome {
    /// An outcome with one line.
    #[must_use]
    pub fn with_line(exit: Exit, line: impl Into<String>) -> Self {
        Self {
            exit,
            lines: vec![line.into()],
        }
    }

    /// Done, nothing to say.
    #[must_use]
    pub const fn done() -> Self {
        Self {
            exit: Exit::Ok,
            lines: Vec::new(),
        }
    }
}
