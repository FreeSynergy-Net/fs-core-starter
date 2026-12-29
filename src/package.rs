//! Reading `program.toml` of an installed program package.
//!
//! Pattern: Adapter - the OS part of reading one file: the folder and the file are opened once without following a link, judged on the open
//! handle (owner is this user, not writable by group or others, a plain file, at most 64 KiB), and the text goes to the program-file format.
//! The format reads text only; the package root is the install folder the module host holds, plus the program's name, never a search.

use std::fs::File;
use std::io::Read as _;
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use fs_core_command::{FormatName, Refusal, RefusalCode};
use fs_core_value::ProgramName;
use fs_format_fsp::{FORMAT_NAME, MAX_PROGRAM_TEXT as MAX_TEXT, ProgramFile, parse_program};
use rustix::fs::{Mode, OFlags, openat};
use rustix::io::Errno;

/// The name of the program file inside the package root.
pub const PROGRAM_FILE: &str = "program.toml";

/// Why the program file was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PackageFault {
    /// No package folder of this program name is installed.
    NotInstalled,
    /// The folder or the file failed a check; the word says which (`package-untrusted`, `package-unreadable`, `package-too-large`).
    Refused(&'static str),
    /// The program-file format refused the text (`fsp-syntax`).
    Syntax(Refusal),
}

fn judge(file: &File) -> Result<std::fs::Metadata, PackageFault> {
    let meta = file
        .metadata()
        .map_err(|_| PackageFault::Refused("package-unreadable"))?;
    if meta.uid() != rustix::process::geteuid().as_raw() || meta.mode() & 0o022 != 0 {
        return Err(PackageFault::Refused("package-untrusted"));
    }
    Ok(meta)
}

/// Opens `name` in `parent` once, without following a link. EVERY open of the chain is `NONBLOCK`, so a FIFO in the place of a folder or the
/// file cannot make the open wait for a writer (a plain file or a folder ignores the flag); the checks come after, on the open handle.
fn open_in(parent: &OwnedFd, name: &str, directory: bool) -> Result<File, PackageFault> {
    let flags = OFlags::RDONLY
        | OFlags::NOFOLLOW
        | OFlags::CLOEXEC
        | OFlags::NONBLOCK
        | if directory {
            OFlags::DIRECTORY
        } else {
            OFlags::empty()
        };
    match openat(parent, name, flags, Mode::empty()) {
        Ok(handle) => Ok(File::from(handle)),
        Err(Errno::NOENT) => Err(PackageFault::NotInstalled),
        Err(Errno::LOOP | Errno::NOTDIR) => Err(PackageFault::Refused("package-untrusted")),
        Err(_) => Err(PackageFault::Refused("package-unreadable")),
    }
}

/// Opens the install folder once; the handle is kept and every program is read through it, so the folder is never opened by its path a
/// second time.
///
/// # Errors
/// [`PackageFault::Refused`] when it is no folder of this user that others cannot write to.
pub fn open_root(path: &Path) -> Result<OwnedFd, PackageFault> {
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::DIRECTORY | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let handle = rustix::fs::open(path, flags, Mode::empty())
        .map_err(|_| PackageFault::Refused("package-untrusted"))?;
    let root = File::from(handle);
    judge(&root)?;
    Ok(OwnedFd::from(root))
}

/// The program file of the program `program` in the install folder `root` (the handle of [`open_root`]).
///
/// # Errors
/// [`PackageFault`]: not installed, a failed check, or a refusal of the format.
pub fn read_program_file(
    root: &OwnedFd,
    program: &ProgramName,
) -> Result<ProgramFile, PackageFault> {
    let folder = open_in(root, &program.to_string(), true)?;
    judge(&folder)?;
    let folder = OwnedFd::from(folder);
    let file = open_in(&folder, PROGRAM_FILE, false)?;
    let meta = judge(&file)?;
    if !meta.is_file() {
        return Err(PackageFault::Refused("package-untrusted"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_TEXT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| PackageFault::Refused("package-unreadable"))?;
    if bytes.len() > MAX_TEXT {
        return Err(PackageFault::Refused("package-too-large"));
    }
    let text = String::from_utf8(bytes).map_err(|_| syntax("the file is not text"))?;
    parse_program(&text).map_err(|error| PackageFault::Syntax(error.refusal()))
}

fn syntax(detail: &str) -> PackageFault {
    PackageFault::Syntax(Refusal {
        code: RefusalCode::FormatSyntax(
            FormatName::parse(FORMAT_NAME).expect("the format name is a kebab word"),
        ),
        detail: Some(detail.to_owned()),
    })
}
