//! The one input: arguments and the name the starter was called by become one command.
//!
//! Pattern: Adapter - the starter reads no notation itself. A program's bare name (`<name>`, or `fs-<name>` as argv0) is turned into the
//! text `fs:program/<name>` and handed to the command-line format together with the other arguments; the format reads and checks it.
//! Only the options `--dev-install <folder>` (the development install folder) and `--quit` (end the running program) are the starter's own.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use fs_core_command::{Command, FormatName, Refusal, RefusalCode, Target};
use fs_core_format_command_line::{FORMAT_NAME, parse};
use fs_core_value::ProgramName;

/// The option that names the install folder.
pub const DEV_INSTALL: &str = "--dev-install";

/// The option that ends a running program: the program keeps running when its window is closed, so quitting is its own word.
pub const QUIT: &str = "--quit";

/// The name of the starter's own program file: called by it, there is no program name in argv0.
const OWN_NAME: &str = "fs-core-starter";

/// One start: the command, and the install folder when one was named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    command: Command,
    install: Option<PathBuf>,
    quit: bool,
}

fn syntax(detail: &str) -> Refusal {
    Refusal {
        code: RefusalCode::FormatSyntax(
            FormatName::parse(FORMAT_NAME).expect("the format name is a kebab word"),
        ),
        detail: Some(detail.to_owned()),
    }
}

/// A bare program name: lower-case letters, digits and hyphens only, so it can never carry a path, a query or an escape.
fn is_bare_name(word: &str) -> bool {
    word.bytes().next().is_some_and(|first| first != b'-')
        && word
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The program a call name stands for: `fs-<name>`, never the starter's own name.
fn program_of(called: &OsStr) -> Option<&str> {
    let file = Path::new(called).file_name()?.to_str()?;
    let name = file.strip_prefix("fs-")?;
    (file != OWN_NAME && is_bare_name(name)).then_some(name)
}

/// Takes `--dev-install <folder>` and `--quit` out of the arguments.
fn split_install(
    arguments: &[String],
) -> Result<(Vec<String>, Option<PathBuf>, bool), Refusal> {
    let mut rest = Vec::new();
    let mut install = None;
    let mut quit = false;
    let mut iterator = arguments.iter();
    while let Some(argument) = iterator.next() {
        if argument == QUIT {
            quit = true;
            continue;
        }
        if argument != DEV_INSTALL {
            rest.push(argument.clone());
            continue;
        }
        let folder = iterator
            .next()
            .ok_or_else(|| syntax("the install folder is missing"))?;
        if install.replace(PathBuf::from(folder)).is_some() {
            return Err(syntax("the install folder is named twice"));
        }
    }
    Ok((rest, install, quit))
}

impl Request {
    /// The request of a start called as `called` with `arguments` (everything after the program name).
    ///
    /// # Errors
    /// The refusal of the command-line format (`command-line-syntax`), also for a bad `--dev-install`.
    pub fn parse(called: &OsStr, arguments: &[String]) -> Result<Self, Refusal> {
        let (mut words, install, quit) = split_install(arguments)?;
        let mut named = false;
        for word in &mut words {
            if is_bare_name(word) {
                *word = format!("fs:program/{word}");
                named = true;
            }
        }
        if !named
            && !words.iter().any(|word| !word.starts_with("--"))
            && let Some(program) = program_of(called)
        {
            words.push(format!("fs:program/{program}"));
        }
        let command = parse(&words).map_err(|error| error.refusal())?;
        Ok(Self {
            command,
            install,
            quit,
        })
    }

    /// A request for a command another format already read (a link of a text, an element of a page), with no install folder.
    #[must_use]
    pub const fn from_command(command: Command) -> Self {
        Self {
            command,
            install: None,
            quit: false,
        }
    }

    /// The one command.
    #[must_use]
    pub const fn command(&self) -> &Command {
        &self.command
    }

    /// The install folder named with `--dev-install`, if any.
    #[must_use]
    pub fn install(&self) -> Option<&Path> {
        self.install.as_deref()
    }

    /// The start asks a running program to end (`--quit`), not to show a window.
    #[must_use]
    pub const fn quit(&self) -> bool {
        self.quit
    }

    /// The program the command opens, if it is a program command.
    #[must_use]
    pub fn program(&self) -> Option<ProgramName> {
        match self.command.target() {
            Target::Program { name, .. } => Some(name.clone()),
            _ => None,
        }
    }
}
