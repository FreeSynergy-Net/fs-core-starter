//! The claim of the single-instance place, and the helpers that reach the socket through the handle of the private folder.
//!
//! Pattern: Active Object with RAII (see [`Serving`]); the claim is the one entry.

use std::io;
use std::os::fd::AsRawFd as _;

use fs_core_os::{OsNode, PrivateFolder};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use fs_connection_local::frame::{read_frame, write_frame};
use fs_core_value::ProgramName;
use rustix::fs::{AtFlags, unlinkat};

use super::serving::{Serving, listen};
use super::wire::{answered, request};

/// The ending of the socket file of a program.
pub const SOCKET_SUFFIX: &str = ".window.sock";

/// Decides whether the running window takes the words (the starter reads them as a request for its own program).
pub type Check = Arc<dyn Fn(&[String]) -> bool + Send + Sync>;

/// What a start learns about the single-instance rule.
pub enum Claim {
    /// This is the first start: it serves the socket until the value is dropped.
    First(Serving),
    /// A window of the program runs: it was told, this start ends. `true` when it took the words.
    HandedOver(bool),
    /// The runtime folder is not usable; the cause says why. The program starts without the single-instance rule.
    Unavailable(Cause),
}

/// Why the single-instance place is not usable (a typed cause; the stable word is [`Cause::word`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Cause {
    /// The runtime folder is not private and ours.
    RuntimeNotPrivate,
    /// The socket of the program could not be reached or made.
    InstanceUnreachable,
}

impl Cause {
    /// The stable word of the cause, for the person and the audit.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::RuntimeNotPrivate => "runtime-dir-not-private",
            Self::InstanceUnreachable => "instance-unreachable",
        }
    }
}

/// Opens the runtime folder and judges it on the handle: the ONE place both the claim and the start of a frontend open it.
pub(crate) fn open_runtime(
    node: &'static dyn OsNode,
    runtime: &Path,
) -> Result<PrivateFolder, Cause> {
    node.private_folder()
        .open_private(runtime)
        .map_err(|_| Cause::RuntimeNotPrivate)
}

/// The path of the socket file `name` through the open handle of the private folder.
pub(crate) fn through(dir: &PrivateFolder, name: &str) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", dir.handle().as_raw_fd())).join(name)
}

/// Removes the file `name` of the private folder, through its handle.
pub(crate) fn forget(dir: &PrivateFolder, name: &str) {
    let _ = unlinkat(dir.handle(), name, AtFlags::empty());
}

fn hand_over(path: &Path, words: &[String], wait: Duration) -> io::Result<bool> {
    let mut stream = UnixStream::connect(path)?;
    stream.set_read_timeout(Some(wait))?;
    stream.set_write_timeout(Some(wait))?;
    write_frame(&mut stream, &request(words)).map_err(|_| io::Error::other("frame"))?;
    let bytes = read_frame(&mut stream).map_err(|_| io::Error::other("frame"))?;
    Ok(answered(&bytes))
}

/// Claims the single-instance place of `program` in the runtime folder `runtime`: the first start serves, a later one hands `words` over.
/// `wait` bounds every read and write.
#[must_use]
pub fn claim(
    node: &'static dyn OsNode,
    runtime: &Path,
    program: &ProgramName,
    words: &[String],
    check: &Check,
    wait: Duration,
) -> Claim {
    match open_runtime(node, runtime) {
        Ok(dir) => claim_in(&Arc::new(dir), program, words, check, wait),
        Err(cause) => Claim::Unavailable(cause),
    }
}

/// The same claim over the runtime folder the caller OPENED already (one open per start: the frontend start uses the same handle).
#[must_use]
pub(crate) fn claim_in(
    dir: &Arc<PrivateFolder>,
    program: &ProgramName,
    words: &[String],
    check: &Check,
    wait: Duration,
) -> Claim {
    let name = format!("{program}{SOCKET_SUFFIX}");
    for _ in 0..2 {
        match hand_over(&through(dir, &name), words, wait) {
            Ok(taken) => return Claim::HandedOver(taken),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            // a socket file nobody listens on is left over from a start that died
            Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => forget(dir, &name),
            Err(_) => return Claim::Unavailable(Cause::InstanceUnreachable),
        }
        match listen(Arc::clone(dir), name.clone(), Arc::clone(check), wait) {
            Ok(serving) => return Claim::First(serving),
            // another first start won the place between the two calls: connect to it
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => {}
            Err(_) => return Claim::Unavailable(Cause::InstanceUnreachable),
        }
    }
    Claim::Unavailable(Cause::InstanceUnreachable)
}
