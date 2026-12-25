//! One window per program: the first start serves `<runtime dir>/<program>.window.sock`, a second start of the same program connects, hands
//! over its words and ends.
//!
//! Pattern: Active Object (a thread owns the listening socket) with RAII (dropping [`Serving`] ends the thread and removes the socket).
//! The schema is `instance.capnp` of the contract: `open(words) -> accepted`. One request and one answer per connection, each one frame of
//! the connector (`fs-core-connector`), the message a plain Cap'n Proto message; no RPC runtime. The runtime folder must be private
//! (`fs-core-os`), and a peer of another user is refused.

use std::io;
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::JoinHandle;
use std::time::Duration;

use capnp::message::{Builder, ReaderOptions};
use fs_core_connector::frame::{read_frame, write_frame};
use fs_core_connector::{RealPeers, accept};
use fs_core_contract::instance_capnp::instance::{open_params, open_results};

/// The ending of the socket file of a program.
pub const SOCKET_SUFFIX: &str = ".window.sock";
/// The most words one hand-over may carry, and the most bytes of one word.
const MAX_WORDS: u32 = 64;
const MAX_WORD_BYTES: usize = 4096;
/// How many hand-overs wait for the window; more are answered `accepted = false`.
const QUEUE: usize = 16;

/// Decides whether the running window takes the words (the starter reads them as a request for its own program).
pub type Check = fn(&[String]) -> bool;

/// What a start learns about the single-instance rule.
pub enum Claim {
    /// This is the first start: it serves the socket until the value is dropped.
    First(Serving),
    /// A window of the program runs: it was told, this start ends. `true` when it took the words.
    HandedOver(bool),
    /// The runtime folder is not usable; the word says why. The program starts without the single-instance rule.
    Unavailable(&'static str),
}

/// The first instance: the thread that serves `Instance`, and the handed-over starts it received.
pub struct Serving {
    /// The words of the later starts of the same program, oldest first.
    pub starts: Receiver<Vec<String>>,
    path: PathBuf,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Serving {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // wake the accept call; the thread sees the flag and ends
        let _ = UnixStream::connect(&self.path);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        let _ = std::fs::remove_file(&self.path);
    }
}

fn request(words: &[String]) -> Vec<u8> {
    let mut message = Builder::new_default();
    let mut list = message
        .init_root::<open_params::Builder<'_>>()
        .init_words(u32::try_from(words.len()).unwrap_or(u32::MAX));
    for (at, word) in (0..).zip(words) {
        list.set(at, word.as_str());
    }
    let mut bytes = Vec::new();
    // writing into a vector cannot fail
    let _ = capnp::serialize::write_message(&mut bytes, &message);
    bytes
}

fn reply(accepted: bool) -> Vec<u8> {
    let mut message = Builder::new_default();
    message
        .init_root::<open_results::Builder<'_>>()
        .set_accepted(accepted);
    let mut bytes = Vec::new();
    let _ = capnp::serialize::write_message(&mut bytes, &message);
    bytes
}

fn words_of(bytes: &[u8]) -> Option<Vec<String>> {
    let message = capnp::serialize::read_message(&mut &bytes[..], ReaderOptions::new()).ok()?;
    let list = message
        .get_root::<open_params::Reader<'_>>()
        .ok()?
        .get_words()
        .ok()?;
    if list.len() > MAX_WORDS {
        return None;
    }
    let mut words = Vec::new();
    for word in list {
        let word = word.ok()?.to_str().ok()?;
        if word.len() > MAX_WORD_BYTES {
            return None;
        }
        words.push(word.to_owned());
    }
    Some(words)
}

fn answered(bytes: &[u8]) -> bool {
    capnp::serialize::read_message(&mut &bytes[..], ReaderOptions::new())
        .ok()
        .and_then(|message| {
            message
                .get_root::<open_results::Reader<'_>>()
                .ok()
                .map(open_results::Reader::get_accepted)
        })
        .unwrap_or(false)
}

fn serve_one(
    mut stream: UnixStream,
    check: Check,
    starts: &SyncSender<Vec<String>>,
    wait: Duration,
) {
    if accept(&stream, &RealPeers).is_err() {
        return;
    }
    let _ = stream.set_read_timeout(Some(wait));
    let _ = stream.set_write_timeout(Some(wait));
    let Ok(bytes) = read_frame(&mut stream) else {
        return;
    };
    let taken =
        words_of(&bytes).is_some_and(|words| check(&words) && starts.try_send(words).is_ok());
    let _ = write_frame(&mut stream, &reply(taken));
}

fn through(dir: &OwnedFd, program: &str) -> PathBuf {
    PathBuf::from(format!("/proc/self/fd/{}", dir.as_raw_fd()))
        .join(format!("{program}{SOCKET_SUFFIX}"))
}

fn hand_over(path: &Path, words: &[String], wait: Duration) -> io::Result<bool> {
    let mut stream = UnixStream::connect(path)?;
    stream.set_read_timeout(Some(wait))?;
    stream.set_write_timeout(Some(wait))?;
    write_frame(&mut stream, &request(words)).map_err(|_| io::Error::other("frame"))?;
    let bytes = read_frame(&mut stream).map_err(|_| io::Error::other("frame"))?;
    Ok(answered(&bytes))
}

fn listen(path: &Path, real: PathBuf, check: Check, wait: Duration) -> io::Result<Serving> {
    let listener = UnixListener::bind(path)?;
    let (sender, starts) = sync_channel(QUEUE);
    let stop = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&stop);
    let thread = std::thread::spawn(move || {
        for stream in listener.incoming() {
            if seen.load(Ordering::SeqCst) {
                return;
            }
            if let Ok(stream) = stream {
                serve_one(stream, check, &sender, wait);
            }
        }
    });
    Ok(Serving {
        starts,
        path: real,
        stop,
        thread: Some(thread),
    })
}

/// Claims the single-instance place of `program` in the runtime folder `runtime`: the first start serves, a later one hands `words` over.
/// `wait` bounds every read and write.
#[must_use]
pub fn claim(
    runtime: &Path,
    program: &str,
    words: &[String],
    check: Check,
    wait: Duration,
) -> Claim {
    let Ok(dir) = fs_core_os::open_private_dir(runtime) else {
        return Claim::Unavailable("runtime-dir-not-private");
    };
    let path = through(&dir, program);
    let real = runtime.join(format!("{program}{SOCKET_SUFFIX}"));
    for _ in 0..2 {
        match hand_over(&path, words, wait) {
            Ok(taken) => return Claim::HandedOver(taken),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            // a socket file nobody listens on is left over from a start that died
            Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                let _ = std::fs::remove_file(&real);
            }
            Err(_) => return Claim::Unavailable("instance-unreachable"),
        }
        match listen(&path, real.clone(), check, wait) {
            Ok(serving) => return Claim::First(serving),
            // another first start won the place between the two calls: connect to it
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => {}
            Err(_) => return Claim::Unavailable("instance-unreachable"),
        }
    }
    Claim::Unavailable("instance-unreachable")
}
