//! The fakes of the module host side: a module service on a real Unix socket (the connector's own `serve`), a fake starter and fake stamps.
//!
//! Pattern: Test Double - the service speaks the real framing and the real `hello` message; only the stamp rule is made up (the stamp
//! bytes are the id of the connection), because the door is another repo.

#![allow(dead_code)]

use std::io;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use capnp::message::Builder;
use fs_connection_local::frame::FrameError;
use fs_connection_local::{
    Answer, Audit, Checker, ConnectionFacts, Handler, Signed, accept, serve,
};
use fs_connection_local_contract::module_capnp::module::hello_results;
use fs_connection_local_contract::{Answer as Wire, Word, encode_answer, split_call};
use fs_core_module::run::{Child, Held, StartSpec, Starter};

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

struct Hello;

impl Handler<()> for Hello {
    fn handle(&self, (): &(), body: &[u8]) -> Answer {
        let Ok((Word::Hello, _)) = split_call(body) else {
            return Answer::Refused("word-unknown");
        };
        let mut message = Builder::new_default();
        {
            let mut root = message.init_root::<hello_results::Builder<'_>>();
            root.set_level(1);
            root.set_provider("fake");
        }
        let mut bytes = Vec::new();
        capnp::serialize::write_message(&mut bytes, &message).unwrap();
        Answer::Body(encode_answer(Wire::Ok(&bytes)))
    }
}

struct Quiet;

impl Audit for Quiet {
    fn refused(&self, _: &ConnectionFacts, _: &dyn std::fmt::Debug) {}
    fn declined(&self, _: &ConnectionFacts, _: &str) {}
    fn dropped(&self, _: &ConnectionFacts, _: &FrameError) {}
}

/// A fake module service on a real socket: every connection is served on a thread of its own.
pub fn listen(socket: &Path) {
    let listener = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            std::thread::spawn(move || {
                let mut link = fs_os_unix_peer::local_link(stream);
                let accepted = accept(&link).unwrap();
                let _ = serve(&mut link, &accepted, &Rule, &Hello, &Quiet);
            });
        }
    });
}

/// What the fake starter does with a start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// The service listens at once.
    Listens,
    /// The process cannot be started.
    Fails,
}

/// What the starter saw.
#[derive(Default)]
pub struct Seen {
    pub starts: AtomicU32,
    pub specs: Mutex<Vec<StartSpec>>,
}

struct FakeChild(Arc<AtomicBool>);

impl Child for FakeChild {
    fn alive(&mut self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    fn end(&mut self, _grace: Duration) {
        self.0.store(false, Ordering::SeqCst);
    }
}

pub struct FakeStarter {
    pub how: Start,
    pub seen: Arc<Seen>,
}

impl Starter for FakeStarter {
    fn start(&self, spec: &StartSpec) -> io::Result<Box<dyn Child>> {
        self.seen.starts.fetch_add(1, Ordering::SeqCst);
        self.seen.specs.lock().unwrap().push(spec.clone());
        match self.how {
            Start::Fails => return Err(io::Error::from(io::ErrorKind::NotFound)),
            Start::Listens => listen(&spec.socket),
        }
        Ok(Box::new(FakeChild(Arc::new(AtomicBool::new(true)))))
    }

    fn hold(&self, _pid: u32) -> io::Result<Box<dyn Held>> {
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }
}
