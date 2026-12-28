//! One row set, two transports: the same module handler (made by the same maker) is judged by the host's handshake over the in-process
//! pair and over a real listening socket; the answers must be the same. Linked and separate differ only in the transport.

#![cfg(unix)]

mod linked_fakes;

use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

use fs_core_connector::{accept, serve};
use fs_core_module::run::{EnsureError, Levels, handshake};
use fs_core_starter::{Serves, Start, link};
use linked_fakes::{Quiet, Rule, Stamper, module, name};

fn start() -> Start {
    Start {
        name: name("tasks"),
        folder: PathBuf::from("tasks-folder"),
    }
}

/// The handshake over the in-process pair.
fn over_the_pair(level: u32) -> Result<u32, EnsureError> {
    let linked = link(
        &module("tasks", &[], level),
        &start(),
        Rule,
        Box::new(Quiet),
    )
    .expect("the module links");
    let said = handshake(linked.link, &name("tasks"), &Stamper, Levels::default())
        .map(|connected| connected.level);
    let _ = linked.served.join();
    said
}

/// The handshake over a listening socket in a private folder: the same maker, the same handler, the accept and serve of a separate module.
fn over_a_socket(level: u32) -> Result<u32, EnsureError> {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a folder in the target");
    let path = dir.path().join("module.sock");
    let listener = UnixListener::bind(&path).expect("the socket binds");
    let maker = module("tasks", &[], level);
    let handler = maker.make(&start()).expect("the maker makes");
    let served = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the host accepts");
        let mut link = fs_core_os::local_link(stream);
        let accepted = accept(&link).expect("the peer is measured");
        serve(&mut link, &accepted, &Rule, &*handler, &Quiet)
    });
    let client = fs_core_os::local_link(UnixStream::connect(&path).expect("the client connects"));
    let said = handshake(client, &name("tasks"), &Stamper, Levels::default())
        .map(|connected| connected.level);
    let _ = served.join();
    said
}

#[test]
fn maker_transports_right_level_is_accepted_the_same_over_both() {
    assert_eq!(over_the_pair(1), over_a_socket(1));
    assert_eq!(over_a_socket(1).unwrap(), 1);
}

#[test]
fn maker_transports_too_old_is_refused_the_same_over_both() {
    assert_eq!(over_the_pair(0), over_a_socket(0));
    assert_eq!(
        over_a_socket(0).err(),
        Some(EnsureError::VersionTooOld {
            said: 0,
            minimum: 1
        })
    );
}

#[test]
fn maker_transports_too_new_is_refused_the_same_over_both() {
    assert_eq!(over_the_pair(2), over_a_socket(2));
    assert_eq!(
        over_a_socket(2).err(),
        Some(EnsureError::VersionTooNew {
            said: 2,
            maximum: 1
        })
    );
}
