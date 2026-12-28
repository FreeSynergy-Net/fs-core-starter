//! Rows of the levels of a linked module: the host's handshake (the same function as for a separate module) runs over the in-process
//! pair and judges the level the made module says: right, too old, too new.

#![cfg(unix)]

use std::path::PathBuf;

use capnp::message::Builder;
use fs_core_connector::frame::FrameError;
use fs_core_connector::{Answer, Audit, Checker, ConnectionFacts, Handler, Signed};
use fs_core_contract::module_capnp::module::hello_results;
use fs_core_contract::{Answer as Wire, Word, encode_answer, split_call};
use fs_core_module::run::{EnsureError, Levels, Mint, handshake};
use fs_core_starter::{MakeRefused, Maker, Serves, Start, link};
use fs_core_value::{CheckedName, ModuleName};

/// The made-up rule of the rows: the stamp bytes are the id of the connection.
struct Rule;

impl Checker for Rule {
    type Verified = ();
    type Reason = &'static str;

    fn check(&self, facts: &ConnectionFacts, signed: Option<&Signed>) -> Result<(), &'static str> {
        match signed {
            Some(s) if s.bytes == facts.connection.as_bytes() => Ok(()),
            _ => Err("stamp"),
        }
    }
}

struct Stamper;

impl Mint for Stamper {
    fn mint(&self, connection: &[u8; 16], _: &ModuleName) -> Option<Signed> {
        Some(Signed {
            bytes: connection.to_vec(),
            signature: [0; 64],
        })
    }
}

/// The module contract's server of a made module: it answers `hello` with its level and nothing else.
struct Hello(u32);

impl Handler<()> for Hello {
    fn handle(&self, (): &(), body: &[u8]) -> Answer {
        let Ok((Word::Hello, _)) = split_call(body) else {
            return Answer::Refused("word-unknown");
        };
        let mut message = Builder::new_default();
        {
            let mut root = message.init_root::<hello_results::Builder<'_>>();
            root.set_level(self.0);
            root.set_provider("linked");
        }
        let mut bytes = Vec::new();
        capnp::serialize::write_message(&mut bytes, &message).expect("a vector takes the bytes");
        Answer::Body(encode_answer(Wire::Ok(&bytes)))
    }
}

struct Quiet;

impl Audit for Quiet {
    fn refused(&self, _: &ConnectionFacts, _: &dyn std::fmt::Debug) {}
    fn declined(&self, _: &ConnectionFacts, _: &str) {}
    fn dropped(&self, _: &ConnectionFacts, _: &FrameError) {}
}

struct Levelled {
    key: ModuleName,
    none: Vec<ModuleName>,
    level: u32,
}

fn module(level: u32) -> Levelled {
    Levelled {
        key: name("tasks"),
        none: Vec::new(),
        level,
    }
}

fn name(text: &str) -> ModuleName {
    ModuleName::parse(text).expect("a test name is a kebab word")
}

impl Maker for Levelled {
    fn key(&self) -> &ModuleName {
        &self.key
    }
    fn needs(&self) -> &[ModuleName] {
        &self.none
    }
}

impl Serves<()> for Levelled {
    fn make(&self, _: &Start) -> Result<Box<dyn Handler<()> + Send>, MakeRefused> {
        Ok(Box::new(Hello(self.level)))
    }
}

fn shaken(level: u32) -> Result<u32, EnsureError> {
    let start = Start {
        name: name("tasks"),
        folder: PathBuf::from("tasks-folder"),
    };
    let linked = link(&module(level), &start, Rule, Box::new(Quiet)).expect("the module links");
    let result = handshake(linked.link, &name("tasks"), &Stamper, Levels::default());
    let said = result.map(|connected| connected.level);
    // the connection (and so the serving thread) ends when the connected client is dropped
    let _ = linked.served.join();
    said
}

#[test]
fn maker_levels_a_linked_module_at_the_right_level_is_accepted() {
    assert_eq!(shaken(1).unwrap(), 1);
}

#[test]
fn maker_levels_a_linked_module_that_is_too_old_is_refused() {
    assert_eq!(
        shaken(0).err(),
        Some(EnsureError::VersionTooOld {
            said: 0,
            minimum: 1
        })
    );
}

#[test]
fn maker_levels_a_linked_module_that_is_too_new_is_refused() {
    assert_eq!(
        shaken(2).err(),
        Some(EnsureError::VersionTooNew {
            said: 2,
            maximum: 1
        })
    );
}
