//! The object host behind the real door: a record is created and listed over the connector words with a REAL stamp.
//!
//! The door is built here from its real parts (key, minter, client) because the writes of the client open only after a signed epoch event,
//! which the miniature `TestDoor` does not offer. Only the decision is a fixed yes. The host, the store (in memory) and the serving layer
//! are the real ones; the kind `Note` of the module `notes` is declared by hand here as a typed table, as the host's own rows do.
//!
//! Pattern: Table of rows - one function per row.

use std::sync::Arc;
use std::time::Duration;

use capnp::message::ReaderOptions;
use capnp::serialize;
use fs_core_command::{Command, Mode, Param, ParamName, Target, encode};
use fs_connection_local::{Answer, ConnectionFacts, Handler};
use fs_connection_local_contract::records_capnp::page;
use fs_connection_local_contract::{Acting, ConnectionId, PeerFacts};
use fs_core_door_client::DoorClient;
use fs_core_door_service::{Decider, Declined, DoorKey, MintRequest, Minter};
use fs_core_object_host::{KindData, ObjectHost};
use fs_core_object_serve::{Decide, Served, Serving};
use fs_core_time::{BootId, Ticks, TicksSource};
use fs_core_value::{CheckedName, CommandWord, ModuleName, Reference};
use fs_objects::spec::Logical::{Ref, Text};
use fs_objects::{Col, Domain, Step, Store, Table};

use crate::runner::install::scratch;
use crate::runner::rows::{Verdict, green, red};

const NOTE: Table = Table {
    name: "notes_note",
    cols: &[
        Col::req("id", Ref),
        Col::req("object", Ref),
        Col::req("title", Text),
        Col::opt("owner", Text),
    ],
    constraints: &[
        "PRIMARY KEY (id)",
        "FOREIGN KEY (object) REFERENCES objects(id) ON DELETE CASCADE",
    ],
    indexes: &[],
};

const PERSON: &str = "urn:uuid:01927f00-0000-7000-8000-0000000000a1";

struct Clock;

impl TicksSource for Clock {
    fn read(&self) -> Option<(BootId, Ticks)> {
        Some((
            BootId::parse("cases-boot").ok()?,
            Ticks::since_boot(Duration::from_secs(100)),
        ))
    }
}

struct Yes;

impl Decider for Yes {
    fn decide(&self, _: &MintRequest, _: Acting, _: u64) -> Result<(), Declined> {
        Ok(())
    }
}

struct Allow;

impl Decide for Allow {
    fn may(&self, _: &Reference, module: &str, _: &str, kind: &str) -> bool {
        module == "notes" && kind == "Note"
    }
}

fn peer() -> PeerFacts {
    PeerFacts {
        uid: 1000,
        pid: 42,
        started: Ticks::since_boot(Duration::from_secs(1)),
    }
}

/// The host behind a serving layer, the door key folder, and a verified call of one person with writes open.
struct World {
    runtime: tokio::runtime::Runtime,
    serving: Serving,
    door: Door,
}

/// A door of real parts: the key, the minter and the client, with the epoch heard so that writes are open. Only the decision is a fixed yes.
pub struct Door {
    _folder: tempfile::TempDir,
    client: DoorClient,
    minter: Minter,
}

impl Door {
    /// A verified call of `person`: a stamp minted by the real minter and checked by the real client.
    ///
    /// # Errors
    /// A text naming the part that refused.
    pub fn verified(&self, person: &str) -> Result<fs_core_door_client::Verified, String> {
        let ask = MintRequest {
            caller: Reference::parse(person).map_err(|why| format!("{why:?}"))?,
            acting: Acting::Person,
            seat: None,
            delegated: None,
            audience: fs_connection_local_contract::names::HostName::parse("host-cases")
                .map_err(|why| format!("{why:?}"))?,
            audiences: Vec::new(),
            home: None,
            principal: None,
            peer: peer(),
            connection: ConnectionId::from_bytes([9; 16]),
        };
        let stamp = self
            .minter
            .mint(&ask, &Yes)
            .map_err(|why| format!("the minter refused: {why:?}"))?;
        let facts = ConnectionFacts {
            connection: ConnectionId::from_bytes([9; 16]),
            peer: peer(),
        };
        self.client
            .verify(&facts, Some(&stamp))
            .map_err(|why| format!("the real client refused a real stamp: {why:?}"))
    }
}

/// The person of number `n` as a reference text.
pub fn person_text(n: u8) -> String {
    format!("urn:uuid:01927f00-0000-7000-8000-0000000000a{n}")
}

/// A door for the rows of a host.
///
/// # Errors
/// A text naming what failed.
pub fn door() -> Result<Door, String> {
    let folder = scratch();
    std::fs::set_permissions(
        folder.path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .map_err(|why| format!("the private folder: {why}"))?;
    let ticks: Arc<dyn TicksSource> = Arc::new(Clock);
    let key = DoorKey::create(folder.path()).map_err(|why| format!("door key: {why:?}"))?;
    let door = DoorClient::new(key.public(), "host-cases", Arc::clone(&ticks));
    let minter = Minter::new(key, ticks, Duration::from_secs(300), 1)
        .map_err(|why| format!("minter: {why:?}"))?;
    door.hear_epoch(
        &minter
            .announce_epoch()
            .map_err(|why| format!("epoch: {why:?}"))?,
    )
    .map_err(|why| format!("the client refused the epoch event: {why:?}"))?;
    Ok(Door {
        _folder: folder,
        client: door,
        minter,
    })
}

fn world() -> Result<World, String> {
    let door = door()?;
    let runtime = tokio::runtime::Runtime::new().map_err(|why| format!("runtime: {why}"))?;
    let store = runtime
        .block_on(async {
            let store = Store::open(":memory:", 0).await?;
            let domain = Domain::new("notes", "notes", &[NOTE], &[Step::Create(&[NOTE])]);
            store.register_domain(&domain, 0).await?;
            Ok::<_, fs_objects::Error>(store)
        })
        .map_err(|why| format!("store: {why:?}"))?;
    let host = ObjectHost::new(store, vec![KindData::new("Note", &NOTE, "title")])
        .map_err(|why| format!("host: {why:?}"))?;
    let serving = Serving::new(
        host,
        runtime.handle().clone(),
        vec![Served {
            module: "notes",
            kind: "Note",
        }],
        Box::new(Allow),
    );
    Ok(World {
        runtime,
        serving,
        door,
    })
}

impl World {
    /// Ask the host with a REAL stamp of `person`.
    fn ask(&self, person: &str, word: &str, params: &[(&str, &str)]) -> Result<Answer, String> {
        let verified = self.door.verified(person)?;
        let target = Target::Word {
            module: ModuleName::parse("notes").map_err(|why| format!("{why:?}"))?,
            word: CommandWord::parse(word).map_err(|why| format!("{why:?}"))?,
        };
        let mut list = Vec::new();
        for (name, value) in params {
            list.push((
                ParamName::parse(name).map_err(|why| format!("{why:?}"))?,
                Param::Text((*value).to_owned()),
            ));
        }
        let command = Command::new(Mode::Act, target, list).map_err(|why| format!("{why:?}"))?;
        let bytes = encode(&command).map_err(|why| format!("{why:?}"))?;
        let _ = &self.runtime;
        Ok(self.serving.handle(&verified, &bytes))
    }
}

/// How many records a list answer carries.
fn listed(answer: &Answer) -> Result<usize, String> {
    let Answer::Body(body) = answer else {
        return Err(format!("the list was refused: {answer:?}"));
    };
    let message = serialize::read_message(&mut &body[..], ReaderOptions::new())
        .map_err(|why| format!("the answer is no message: {why}"))?;
    let page = message
        .get_root::<page::Reader>()
        .map_err(|why| format!("the answer is no page: {why}"))?;
    let records = page
        .get_records()
        .map_err(|why| format!("no records field: {why}"))?;
    Ok(records.len() as usize)
}

/// A record is created over the word `create` with a real stamp.
pub fn create() -> Verdict {
    let world = match world() {
        Ok(world) => world,
        Err(why) => return red(why),
    };
    match world.ask(PERSON, "create", &[("title", "first")]) {
        Ok(Answer::Body(_)) => green(
            "the host created a record of the kind Note over the word create; the stamp was minted and checked by the real door parts",
        ),
        Ok(other) => red(format!("create was refused: {other:?}")),
        Err(why) => red(why),
    }
}

/// The record the person created is listed for that person and for nobody else.
pub fn list() -> Verdict {
    let world = match world() {
        Ok(world) => world,
        Err(why) => return red(why),
    };
    if let Err(why) = world.ask(PERSON, "create", &[("title", "first")]) {
        return red(why);
    }
    let mine = world
        .ask(PERSON, "list", &[])
        .and_then(|answer| listed(&answer));
    let other = world
        .ask("urn:uuid:01927f00-0000-7000-8000-0000000000a2", "list", &[])
        .and_then(|answer| listed(&answer));
    match (mine, other) {
        (Ok(1), Ok(0)) => green(
            "the owner lists the one record, another person lists none (the owner is the stamp)",
        ),
        (mine, other) => red(format!(
            "owner sees {mine:?}, another person sees {other:?}; wanted 1 and 0"
        )),
    }
}
