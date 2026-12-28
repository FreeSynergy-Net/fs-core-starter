//! The scaffolding of the files rows over the real object host: the typed tables of Folder, File, Picture and Link, an in-memory content store
//! behind the host's own port, a media finder that proves a PNG head only, and the rig that holds the host and a door of real parts.
//!
//! Pattern: Fixture - one rig per row, built from data; the rows are in `files_host.rs` and `files_links.rs`.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use fs_core_object_host::{
    CEILING_FLOOR, ContentFault, ContentRead, ContentStore, ContentWriter, KindData, MediaFinder,
    ObjectHost,
};
use fs_core_value::{DIGEST_LEN, Digest};
use fs_objects::spec::Logical::{Ref, Text};
use fs_objects::{Col, Domain, Step, Store, Table};

use crate::runner::records_host::{Door, door, person_text};

pub const NOW: i64 = 1_794_823_200_000;
pub const PNG_HEAD: &[u8] = b"\x89PNG\r\n\x1a\n";

const fn table(name: &'static str, cols: &'static [Col]) -> Table {
    Table {
        name,
        cols,
        constraints: &[
            "PRIMARY KEY (id)",
            "FOREIGN KEY (object) REFERENCES objects(id) ON DELETE CASCADE",
        ],
        indexes: &[],
    }
}

const FOLDER: Table = table(
    "files_folder",
    &[
        Col::req("id", Ref),
        Col::req("object", Ref),
        Col::req("name", Text),
    ],
);
const FILE: Table = table(
    "files_file",
    &[
        Col::req("id", Ref),
        Col::req("object", Ref),
        Col::req("name", Text),
        Col::opt("parent", Ref),
        Col::opt("size", Text),
        Col::opt("digest", Text),
        Col::opt("media_type", Text),
    ],
);
const PICTURE: Table = table(
    "files_picture",
    &[
        Col::req("id", Ref),
        Col::req("object", Ref),
        Col::req("name", Text),
    ],
);
const LINK: Table = table(
    "files_link",
    &[
        Col::req("id", Ref),
        Col::req("object", Ref),
        Col::req("name", Text),
        Col::opt("target", Ref),
    ],
);

type Held = Arc<Mutex<HashMap<[u8; DIGEST_LEN], Vec<u8>>>>;

struct Memory(Held);

struct Open {
    held: Held,
    bytes: Vec<u8>,
}

impl ContentWriter for Open {
    fn write(&mut self, chunk: &[u8]) -> Result<(), ContentFault> {
        self.bytes.extend_from_slice(chunk);
        Ok(())
    }
    fn finish(self: Box<Self>, digest: &Digest) -> Result<(), ContentFault> {
        self.held
            .lock()
            .map_err(|_| ContentFault::Missing)?
            .entry(*digest.as_bytes())
            .or_insert(self.bytes);
        Ok(())
    }
    fn abort(self: Box<Self>) {}
}

impl ContentStore for Memory {
    fn begin(&self) -> Result<Box<dyn ContentWriter>, ContentFault> {
        Ok(Box::new(Open {
            held: Arc::clone(&self.0),
            bytes: Vec::new(),
        }))
    }
    fn open(&self, digest: &Digest) -> Result<Box<dyn ContentRead>, ContentFault> {
        let held = self.0.lock().map_err(|_| ContentFault::Missing)?;
        let bytes = held
            .get(digest.as_bytes())
            .ok_or(ContentFault::Missing)?
            .clone();
        Ok(Box::new(Cursor::new(bytes)))
    }
    fn delete(&self, digest: &Digest) -> Result<(), ContentFault> {
        self.0
            .lock()
            .map_err(|_| ContentFault::Failed)?
            .remove(digest.as_bytes());
        Ok(())
    }
}

struct PngOnly;

impl MediaFinder for PngOnly {
    fn find(&self, head: &[u8]) -> Option<String> {
        head.starts_with(PNG_HEAD).then(|| "image/png".to_owned())
    }
}

pub struct Rig {
    pub runtime: tokio::runtime::Runtime,
    pub host: ObjectHost,
    pub door: Door,
}

pub fn rig() -> Result<Rig, String> {
    let door = door()?;
    let runtime = tokio::runtime::Runtime::new().map_err(|why| format!("runtime: {why}"))?;
    let host = runtime
        .block_on(async {
            let store = Store::open(":memory:", 0).await?;
            let domain = Domain::new(
                "files",
                "files",
                &[FOLDER, FILE, PICTURE, LINK],
                &[Step::Create(&[FOLDER, FILE, PICTURE, LINK])],
            );
            store.register_domain(&domain, 0).await?;
            Ok::<_, fs_objects::Error>(store)
        })
        .map_err(|why| format!("store: {why:?}"))
        .and_then(|store| {
            ObjectHost::new(
                store,
                vec![
                    KindData::new("Folder", &FOLDER, "name"),
                    KindData::new("File", &FILE, "name")
                        .reference("parent", "Folder")
                        .content_fields("size", "digest", "media-type"),
                    KindData::new("Picture", &PICTURE, "name"),
                    KindData::new("Link", &LINK, "name").link("target", "File"),
                ],
            )
            .map_err(|why| format!("host: {why:?}"))
        })?
        .with_content(
            Arc::new(Memory(Arc::default())),
            Arc::new(PngOnly),
            CEILING_FLOOR,
        );
    Ok(Rig {
        runtime,
        host,
        door,
    })
}

pub fn fields(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

impl Rig {
    pub fn create(&self, kind: &str, who: u8, list: &[(&str, &str)]) -> Result<String, String> {
        let verified = self.door.verified(&person_text(who))?;
        let grant = verified.write().map_err(|why| format!("{why:?}"))?;
        self.runtime
            .block_on(self.host.create(kind, &fields(list), &grant, NOW))
            .map(|made| made.id.to_string())
            .map_err(|why| format!("create {kind}: {}", why.code()))
    }

    pub fn list(&self, kind: &str, who: u8) -> Result<Vec<Vec<(String, String)>>, String> {
        let verified = self.door.verified(&person_text(who))?;
        let page = self
            .runtime
            .block_on(self.host.list(kind, &verified, None, 50))
            .map_err(|why| format!("list {kind}: {}", why.code()))?;
        Ok(page.records.into_iter().map(|r| r.values).collect())
    }
}

pub fn value<'a>(row: &'a [(String, String)], name: &str) -> Option<&'a str> {
    row.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
}
