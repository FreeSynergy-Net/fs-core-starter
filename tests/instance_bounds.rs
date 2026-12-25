//! The bounds and the checks of the instance socket, row by row: what is not a message, too many words, a word over the bound, a peer of
//! another user, words for another program, and the socket removed through the handle of the folder.
//!
//! Pattern: Conformance rows - one connection of the serving side is run on a socket pair, so a row sees exactly what the side answers
//! and what it queued.

#![cfg(unix)]

mod support;

use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Duration;

use fs_core_connector::frame::{read_frame, write_frame};
use fs_core_connector::{PeerLookup, RealPeers};
use fs_core_contract::PeerFacts;
use fs_core_os::PeerError;
use fs_core_starter::instance::{
    Check, Claim, MAX_WORD_BYTES, MAX_WORDS, SOCKET_SUFFIX, answered, claim, queue, request,
    serve_one,
};
use support::{Start, arguments, name, world};

const WAIT: Duration = Duration::from_secs(2);

/// A peer lookup that measures the peer for real and says it is another user.
struct OtherUser;

impl PeerLookup for OtherUser {
    fn facts(&self, socket: &UnixStream) -> Result<PeerFacts, PeerError> {
        fs_core_os::peer_facts(socket)
    }

    fn same_user(&self, _: &PeerFacts) -> bool {
        false
    }
}

/// What one connection came to: whether the reply said `accepted` (`None` when nothing was answered) and how many hand-overs were queued.
fn exchange(
    frame: &[u8],
    peers: &dyn PeerLookup,
    check: &(dyn Fn(&[String]) -> bool + Send + Sync),
) -> (Option<bool>, usize) {
    let (mut client, server) = UnixStream::pair().unwrap();
    let (sender, queued) = queue();
    let asking = std::thread::spawn({
        let frame = frame.to_vec();
        move || {
            let _ = write_frame(&mut client, &frame);
            read_frame(&mut client).ok().map(|bytes| answered(&bytes))
        }
    });
    serve_one(server, check, &sender, peers, WAIT);
    (asking.join().unwrap(), queued.try_iter().count())
}

fn takes_all(_: &[String]) -> bool {
    true
}

fn words(count: usize, bytes: usize) -> Vec<String> {
    vec!["x".repeat(bytes); count]
}

/// I-1: bytes that are no Cap'n Proto message are answered `accepted = false`, nothing is queued, the check is never asked.
#[test]
fn i1_bytes_that_are_no_message_are_refused() {
    let asked = |_: &[String]| panic!("the check was asked");
    for garbage in [&[1_u8, 2, 3, 4, 5][..], &[0xff; 64], &[]] {
        assert_eq!(exchange(garbage, &RealPeers, &asked), (Some(false), 0));
    }
}

/// I-2: 64 words are taken, 65 are not.
#[test]
fn i2_more_than_the_most_words_are_refused() {
    let most = usize::try_from(MAX_WORDS).unwrap();
    assert_eq!(
        exchange(&request(&words(most, 1)), &RealPeers, &takes_all),
        (Some(true), 1)
    );
    assert_eq!(
        exchange(&request(&words(most + 1, 1)), &RealPeers, &takes_all),
        (Some(false), 0)
    );
}

/// I-3: a word of exactly 4096 bytes is taken, one byte more is not.
#[test]
fn i3_a_word_over_the_bound_is_refused() {
    assert_eq!(
        exchange(&request(&words(1, MAX_WORD_BYTES)), &RealPeers, &takes_all),
        (Some(true), 1)
    );
    assert_eq!(
        exchange(
            &request(&words(1, MAX_WORD_BYTES + 1)),
            &RealPeers,
            &takes_all
        ),
        (Some(false), 0)
    );
}

/// I-4: a peer a lookup says is another user gets no answer and nothing is queued (the real lookup takes the same words).
#[test]
fn i4_a_peer_of_another_user_is_refused() {
    let frame = request(&arguments(&["fs:program/notes"]));
    assert_eq!(exchange(&frame, &OtherUser, &takes_all), (None, 0));
    assert_eq!(exchange(&frame, &RealPeers, &takes_all), (Some(true), 1));
}

/// I-5: words that name ANOTHER program than the window's are refused by the check the starter gives, nothing is queued.
#[test]
fn i5_words_for_another_program_are_refused() {
    let rig = world(
        Start::Listens,
        fs_core_command::CommandAnswer::Record(support::record()),
    );
    let check: Check = Arc::new(|words: &[String]| words == ["fs:program/notes"]);
    let Claim::First(serving) = claim(&rig.runtime, &name("notes"), &[], &check, WAIT) else {
        panic!("the first claim serves");
    };
    for other in ["fs:program/tasks", "fs:tasks.new-task"] {
        let sent = arguments(&[other]);
        assert!(matches!(
            claim(&rig.runtime, &name("notes"), &sent, &check, WAIT),
            Claim::HandedOver(false)
        ));
    }
    assert!(serving.starts.try_recv().is_err());
}

/// I-6: the socket is removed through the handle of the folder: it is gone from the folder even when that folder was renamed while the
/// window ran.
#[test]
fn i6_the_socket_is_removed_through_the_handle() {
    let rig = world(
        Start::Listens,
        fs_core_command::CommandAnswer::Record(support::record()),
    );
    let check: Check = Arc::new(takes_all);
    let Claim::First(serving) = claim(&rig.runtime, &name("notes"), &[], &check, WAIT) else {
        panic!("the first claim serves");
    };
    let moved = rig.dir.path().join("moved");
    std::fs::rename(&rig.runtime, &moved).unwrap();
    assert!(moved.join(format!("notes{SOCKET_SUFFIX}")).exists());
    drop(serving);
    assert!(!moved.join(format!("notes{SOCKET_SUFFIX}")).exists());
}
