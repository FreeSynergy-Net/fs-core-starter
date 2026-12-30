//! Rows of the host half of the attach: the hello is judged by the lists of the composition root (no default), the description comes from
//! the installed program file, the view session is the record the host holds, and the data words say `not-wired` until they are wired.

#![cfg(unix)]

use fs_connection_local::AttachHost;
use fs_connection_local_contract::AttachWord;
use fs_core_starter::{
    AttachSupport, MAX_VIEW_SESSION_BYTES, ProgramAttachHost, ViewSessionTooLarge,
};
use fs_core_value::{CheckedName as _, ProgramName};
use semver::Version;

fn contacts() -> (ProgramName, Version) {
    (
        ProgramName::parse("contacts").expect("name"),
        Version::new(0, 1, 0),
    )
}

fn host() -> ProgramAttachHost {
    let (name, version) = contacts();
    ProgramAttachHost::new(
        &name,
        &version,
        b"name = \"contacts\"".to_vec(),
        AttachSupport {
            engines: vec!["blinc".to_owned()],
            themes: vec!["light".to_owned()],
            levels: 1..=3,
            tables: vec![[7; 32]],
        },
    )
}

/// A-1: the hello is judged against the lists; nothing outside them passes and there is no default.
#[test]
fn a1_the_hello_words_are_judged_against_the_lists() {
    let host = host();
    assert!(host.knows_engine("blinc") && !host.knows_engine("tui"));
    assert!(host.knows_theme("light") && !host.knows_theme("dark"));
    assert!(
        host.serves_level(1)
            && host.serves_level(3)
            && !host.serves_level(0)
            && !host.serves_level(4)
    );
    assert!(host.knows_table(&[7; 32]) && !host.knows_table(&[8; 32]));
}

/// A-2: `description` answers a message; a description over the bound is refused with its own code.
#[test]
fn a2_the_description_comes_from_the_program_file() {
    let answer = host()
        .answer(AttachWord::Description, &[])
        .expect("description");
    assert_ne!(answer, Vec::<u8>::new());
    let (name, version) = contacts();
    let huge = ProgramAttachHost::new(
        &name,
        &version,
        vec![0; fs_connection_local_contract::MAX_DOCUMENT_BYTES + 1],
        AttachSupport {
            engines: vec![],
            themes: vec![],
            levels: 1..=1,
            tables: vec![],
        },
    );
    assert_eq!(
        huge.answer(AttachWord::Description, &[]),
        Err("description-too-large")
    );
}

/// A-3: the view session is what the host holds: none before it is set, the record after.
#[test]
fn a3_the_view_session_is_the_record_the_host_holds() {
    let host = host();
    assert_eq!(
        host.answer(AttachWord::ViewSession, &[]),
        Err("no-view-session")
    );
    host.set_view_session(b"session".to_vec()).expect("set");
    assert_eq!(
        host.answer(AttachWord::ViewSession, &[]),
        Ok(b"session".to_vec())
    );
}

/// A-4: the data words are not wired to the module host yet, and the two words that are no answers are refused.
#[test]
fn a4_the_data_words_say_not_wired() {
    let host = host();
    for word in [AttachWord::Page, AttachWord::Changes, AttachWord::Watch] {
        assert_eq!(host.answer(word, &[]), Err("not-wired"), "{word:?}");
    }
    for word in [AttachWord::Attach, AttachWord::Detach] {
        assert_eq!(
            host.answer(word, &[]),
            Err("not-an-answer-word"),
            "{word:?}"
        );
    }
}

/// A-5: a view-session record over the bound is refused and the held record stays.
#[test]
fn a5_the_view_session_record_is_bounded() {
    let host = host();
    host.set_view_session(b"session".to_vec()).expect("set");
    assert_eq!(
        host.set_view_session(vec![0; MAX_VIEW_SESSION_BYTES + 1]),
        Err(ViewSessionTooLarge)
    );
    assert_eq!(
        host.answer(AttachWord::ViewSession, &[]),
        Ok(b"session".to_vec())
    );
}

/// A-6: the start command of a program is its own name: called as `fs-contacts` the starter takes the program `contacts`, with no argument.
#[test]
fn a6_a_program_opens_as_fs_name() {
    let request =
        fs_core_starter::Request::parse(std::ffi::OsStr::new("/usr/bin/fs-contacts"), &[])
            .expect("the call name is a program");
    assert_eq!(request.program(), Some(contacts().0));
}
