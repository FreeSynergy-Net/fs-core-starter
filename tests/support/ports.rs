//! The fakes of the starter's ports: the door side, the workflow host and the start of frontends, recording what the starter did.
//!
//! Pattern: Test Double - each one scripted by the row; the recording view counts the words the starter used.

#![allow(dead_code)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use fs_connection_local::Signed;
use fs_core_command::FrontendName;
use fs_core_command::{Command, CommandAnswer, encode};
use fs_core_starter::{
    ActPort, FrontendExit, FrontendHandle, FrontendRefusal, FrontendRun, StampSource,
};
use fs_core_value::ModuleName;
use fs_core_value::{PartyKind, PersonRef, ProgramName, Reference};

pub fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

pub fn person() -> PersonRef {
    PersonRef {
        id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
        kind: PartyKind::Person,
        frozen_copy: None,
    }
}

/// The door side: the id of the connection is the stamp; an act carries a fixed stamp, or none.
pub struct FakeDoor {
    pub act_stamp: bool,
    pub names_actor: bool,
}

impl StampSource for FakeDoor {
    fn for_module(&self, connection: &[u8; 16], _: &ModuleName) -> Option<Signed> {
        Some(Signed {
            bytes: connection.to_vec(),
            signature: [0; 64],
        })
    }

    fn for_act(&self) -> Option<Signed> {
        self.act_stamp.then(|| Signed {
            bytes: vec![7; 16],
            signature: [0; 64],
        })
    }

    fn actor(&self) -> Option<PersonRef> {
        self.names_actor.then(person)
    }
}

/// The workflow host: records the canonical bytes of every command it was given and answers as scripted.
pub struct FakeActs {
    pub seen: Mutex<Vec<Vec<u8>>>,
    pub answer: CommandAnswer,
}

impl ActPort for FakeActs {
    fn act(&self, command: &Command, _: &Signed) -> CommandAnswer {
        self.seen.lock().unwrap().push(encode(command).unwrap());
        self.answer.clone()
    }
}

/// One frontend the starter started: what it was started for, and how it is to end (the row sets `exit`).
pub struct Run {
    pub program: ProgramName,
    pub frontend: FrontendName,
    pub exit: Mutex<Option<FrontendExit>>,
    pub raises: AtomicU32,
    pub stopped: AtomicU32,
}

struct Handle(Arc<Run>);

impl FrontendHandle for Handle {
    fn exit(&mut self) -> Option<FrontendExit> {
        *self.0.exit.lock().unwrap()
    }

    fn raise(&mut self) {
        self.0.raises.fetch_add(1, Ordering::SeqCst);
    }

    fn stop(&mut self) {
        self.0.stopped.fetch_add(1, Ordering::SeqCst);
        *self.0.exit.lock().unwrap() = Some(FrontendExit::Ok);
    }
}

/// The fake start of frontends: it records every start, and a row ends a frontend by setting its exit.
#[derive(Default)]
pub struct Frontends {
    pub runs: Mutex<Vec<Arc<Run>>>,
    pub refuse: Mutex<Option<&'static str>>,
}

impl Frontends {
    /// How many frontends were started.
    pub fn started(&self) -> usize {
        self.runs.lock().unwrap().len()
    }

    /// The frontends that run now (no exit set).
    pub fn running(&self) -> Vec<Arc<Run>> {
        self.runs
            .lock()
            .unwrap()
            .iter()
            .filter(|run| run.exit.lock().unwrap().is_none())
            .cloned()
            .collect()
    }

    /// The raises of all frontends together.
    pub fn raises(&self) -> u32 {
        self.runs
            .lock()
            .unwrap()
            .iter()
            .map(|run| run.raises.load(Ordering::SeqCst))
            .sum()
    }
}

impl FrontendRun for Frontends {
    fn start(
        &self,
        program: &ProgramName,
        frontend: &FrontendName,
        _: &std::path::Path,
        _: &fs_core_os::PrivateFolder,
    ) -> Result<Box<dyn FrontendHandle>, FrontendRefusal> {
        if let Some(word) = *self.refuse.lock().unwrap() {
            return Err(FrontendRefusal(word));
        }
        let run = Arc::new(Run {
            program: program.clone(),
            frontend: frontend.clone(),
            exit: Mutex::new(None),
            raises: AtomicU32::new(0),
            stopped: AtomicU32::new(0),
        });
        self.runs.lock().unwrap().push(Arc::clone(&run));
        Ok(Box::new(Handle(run)))
    }
}

pub fn count(counter: &AtomicU32) -> u32 {
    counter.load(Ordering::SeqCst)
}
