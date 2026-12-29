//! The scaffolding of the tree rows over the real object host: the typed tables of Folder and File with the host's member spec (parent, compare
//! key, format), the rig with a door of real parts, and the one way a row ends in a verdict.
//!
//! Pattern: Fixture - one rig per row, built from data; the rows are in `files_tree.rs` and `files_tree_linux.rs`.

use std::sync::Arc;

use fs_core_format_path::PathFormat;
use fs_core_object_host::{KindData, MemberSpec, ObjectHost};
use fs_core_value::ObjectId;
use fs_objects::spec::Logical::{Ref, Text};
use fs_objects::{Col, Domain, Step, Store, Table};

use crate::runner::records_host::{Door, door, person_text};
use crate::runner::rows::{Verdict, green, red};

pub const NOW: i64 = 1_794_823_200_000;

const COLS: &[Col] = &[
    Col::req("id", Ref),
    Col::req("object", Ref),
    Col::req("name", Text),
    Col::opt("parent", Ref),
    Col::req("name_key", Text),
    Col::opt("format", Text),
];

const fn table(name: &'static str) -> Table {
    Table {
        name,
        cols: COLS,
        constraints: &[
            "PRIMARY KEY (id)",
            "FOREIGN KEY (object) REFERENCES objects(id) ON DELETE CASCADE",
        ],
        indexes: &[],
    }
}

const FOLDER: Table = table("files_tree_folder");
const FILE: Table = table("files_tree_file");

pub struct Rig {
    pub runtime: tokio::runtime::Runtime,
    pub host: Arc<ObjectHost>,
    pub door: Door,
}

pub fn rig() -> Result<Rig, String> {
    let door = door()?;
    let runtime = tokio::runtime::Runtime::new().map_err(|why| format!("runtime: {why}"))?;
    let store = runtime
        .block_on(async {
            let store = Store::open(":memory:", 0).await?;
            let domain = Domain::new(
                "files",
                "files",
                &[FOLDER, FILE],
                &[Step::Create(&[FOLDER, FILE])],
            );
            store.register_domain(&domain, 0).await?;
            Ok::<_, fs_objects::Error>(store)
        })
        .map_err(|why| format!("store: {why:?}"))?;
    let spec = || MemberSpec::new("parent", "name_key", "format").with_space("entries");
    let host = ObjectHost::new(
        store,
        vec![
            KindData::new("Folder", &FOLDER, "name")
                .reference("parent", "Folder")
                .members(spec()),
            KindData::new("File", &FILE, "name")
                .reference("parent", "Folder")
                .members(spec()),
        ],
    )
    .map_err(|why| format!("host: {why:?}"))?;
    Ok(Rig {
        runtime,
        host: Arc::new(host),
        door,
    })
}

impl Rig {
    /// A root folder of person 1 with a portable tree.
    pub fn root(&self, name: &str) -> Result<ObjectId, String> {
        self.root_of(name, PathFormat::Portable)
    }

    /// A root folder of person 1; the name format of its tree is fixed here.
    pub fn root_of(&self, name: &str, format: PathFormat) -> Result<ObjectId, String> {
        let verified = self.door.verified(&person_text(1))?;
        let grant = verified.write().map_err(|why| format!("{why:?}"))?;
        self.runtime
            .block_on(
                self.host
                    .member_create("Folder", None, name, Some(format), &[], &grant, NOW),
            )
            .map(|made| made.id)
            .map_err(|why| format!("root {name}: {}", why.code()))
    }

    /// A member of person 1; the answer is the id or the code of the refusal.
    pub fn make(&self, kind: &str, parent: ObjectId, name: &str) -> Result<ObjectId, String> {
        let verified = self.door.verified(&person_text(1))?;
        let grant = verified.write().map_err(|why| format!("{why:?}"))?;
        self.runtime
            .block_on(
                self.host
                    .member_create(kind, Some(parent), name, None, &[], &grant, NOW),
            )
            .map(|made| made.id)
            .map_err(|why| why.code().to_owned())
    }

    pub fn names(&self, kind: &str, parent: ObjectId) -> Result<Vec<String>, String> {
        let verified = self.door.verified(&person_text(1))?;
        self.runtime
            .block_on(self.host.members(kind, Some(parent), &verified, None, 100))
            .map(|page| page.members.into_iter().map(|m| m.name).collect())
            .map_err(|why| why.code().to_owned())
    }

    /// Moves member `id` (revision `expect`) of `kind` into `parent`; the code of the refusal on failure.
    pub fn move_to(
        &self,
        kind: &str,
        id: ObjectId,
        expect: u64,
        parent: ObjectId,
    ) -> Result<(), String> {
        let verified = self.door.verified(&person_text(1))?;
        let grant = verified.write().map_err(|why| format!("{why:?}"))?;
        self.runtime
            .block_on(self.host.member_move(kind, id, expect, parent, &grant, NOW))
            .map(|_| ())
            .map_err(|why| why.code().to_owned())
    }
}

pub fn verdict(result: Result<String, String>) -> Verdict {
    match result {
        Ok(reason) => green(&reason),
        Err(why) => red(why),
    }
}
