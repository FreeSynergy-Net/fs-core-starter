//! The first instance: the thread that serves `Instance`, and what it does with one connection.
//!
//! Pattern: Active Object (a thread owns the listening socket) with RAII (dropping [`Serving`] ends the thread and removes the socket
//! through the handle of the private folder, never through its path text).

use std::io;
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::JoinHandle;
use std::time::Duration;

use fs_connection_local::accept;
use fs_connection_local::frame::{read_frame, write_frame};
use fs_core_os::PrivateFolder;

use super::claim::{Check, forget, through};
use super::wire::{reply, words_of};

/// How many hand-overs wait for the window; more are answered `accepted = false`.
const QUEUE: usize = 16;

/// The first instance: the words of the later starts of the same program, and the socket until it is dropped.
pub struct Serving {
    /// The words of the later starts of the same program, oldest first.
    pub starts: Receiver<Vec<String>>,
    dir: Arc<PrivateFolder>,
    name: String,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Serving {
    /// The runtime folder this serving was claimed in: a later start of the frontend uses the same opened handle.
    pub(crate) fn folder(&self) -> &PrivateFolder {
        &self.dir
    }
}

impl Drop for Serving {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // wake the accept call; the thread sees the flag and ends
        let _ = UnixStream::connect(through(&self.dir, &self.name));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        forget(&self.dir, &self.name);
    }
}

/// Serves ONE connection: a peer of another user or one that cannot be measured gets nothing; otherwise the words are
/// read within their bounds, and `accepted` is true only when `check` takes them and they are queued in `starts`.
pub fn serve_one(
    stream: UnixStream,
    check: &(dyn Fn(&[String]) -> bool + Send + Sync),
    starts: &SyncSender<Vec<String>>,
    wait: Duration,
) {
    let _ = stream.set_read_timeout(Some(wait));
    let _ = stream.set_write_timeout(Some(wait));
    let mut stream = fs_os_unix_peer::local_link(stream);
    if accept(&stream).is_err() {
        return;
    }
    let Ok(bytes) = read_frame(&mut stream) else {
        return;
    };
    let taken =
        words_of(&bytes).is_some_and(|words| check(&words) && starts.try_send(words).is_ok());
    let _ = write_frame(&mut stream, &reply(taken));
}

/// A queue for the words that were taken: its two ends.
#[must_use]
pub fn queue() -> (SyncSender<Vec<String>>, Receiver<Vec<String>>) {
    sync_channel(QUEUE)
}

pub(super) fn listen(
    dir: Arc<PrivateFolder>,
    name: String,
    check: Check,
    wait: Duration,
) -> io::Result<Serving> {
    let listener = UnixListener::bind(through(&dir, &name))?;
    let (sender, starts) = queue();
    let stop = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&stop);
    let thread = std::thread::spawn(move || {
        for stream in listener.incoming() {
            if seen.load(Ordering::SeqCst) {
                return;
            }
            if let Ok(stream) = stream {
                serve_one(stream, &*check, &sender, wait);
            }
        }
    });
    Ok(Serving {
        starts,
        dir,
        name,
        stop,
        thread: Some(thread),
    })
}
