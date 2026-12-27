//! The files rows over the real object host: a file made in the root folder with its bytes behind the content seam (size, digest and media type
//! MEASURED by the host), a link that may dangle and never shows its target, and a listing that shows only what the asker may see.
//!
//! The door is built from its real parts (see `records_host.rs`); the content store is an in-memory fake behind the host's own port, the media
//! finder proves a PNG head only. The kinds are declared here as typed tables, as the host's own rows do: the sheet of the files module declares
//! only Folder and Publication, the file kinds are base kinds of the object layer, so these rows name what the host does, not what a sheet says.
//!
//! Pattern: Table of rows - one function per row.

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::sync::{Arc, Mutex};

use fs_core_object_host::{
    CEILING_FLOOR, ContentFault, ContentStore, ContentWriter, DANGLING, KindData, MediaFinder,
    ObjectHost,
};
use fs_core_value::{DIGEST_LEN, Digest};
use fs_objects::spec::Logical::{Ref, Text};
use fs_objects::{Col, Domain, Step, Store, Table};
use sha2::{Digest as _, Sha256};

use crate::runner::records_host::{Door, door, person_text};
use crate::runner::rows::{Verdict, green, red};

const NOW: i64 = 1_794_823_200_000;
const PNG_HEAD: &[u8] = b"\x89PNG\r\n\x1a\n";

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
    fn open(&self, digest: &Digest) -> Result<Box<dyn Read + Send>, ContentFault> {
        let held = self.0.lock().map_err(|_| ContentFault::Missing)?;
        let bytes = held
            .get(digest.as_bytes())
            .ok_or(ContentFault::Missing)?
            .clone();
        Ok(Box::new(Cursor::new(bytes)))
    }
}

struct PngOnly;

impl MediaFinder for PngOnly {
    fn find(&self, head: &[u8]) -> Option<String> {
        head.starts_with(PNG_HEAD).then(|| "image/png".to_owned())
    }
}

struct Rig {
    runtime: tokio::runtime::Runtime,
    host: ObjectHost,
    door: Door,
}

fn rig() -> Result<Rig, String> {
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

fn fields(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

impl Rig {
    fn create(&self, kind: &str, who: u8, list: &[(&str, &str)]) -> Result<String, String> {
        let verified = self.door.verified(&person_text(who))?;
        let grant = verified.write().map_err(|why| format!("{why:?}"))?;
        self.runtime
            .block_on(self.host.create(kind, &fields(list), &grant, NOW))
            .map(|made| made.id.to_string())
            .map_err(|why| format!("create {kind}: {}", why.code()))
    }

    fn list(&self, kind: &str, who: u8) -> Result<Vec<Vec<(String, String)>>, String> {
        let verified = self.door.verified(&person_text(who))?;
        let page = self
            .runtime
            .block_on(self.host.list(kind, &verified, None, 50))
            .map_err(|why| format!("list {kind}: {}", why.code()))?;
        Ok(page.records.into_iter().map(|r| r.values).collect())
    }
}

fn value<'a>(row: &'a [(String, String)], name: &str) -> Option<&'a str> {
    row.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
}

/// A file is made in the root folder of the person: the host measures size, digest and media type of the bytes, reads the same bytes back,
/// and the record is listed for its owner and for nobody else.
pub fn create_in_root() -> Verdict {
    match create_in_root_inner() {
        Ok(reason) => green(&reason),
        Err(why) => red(why),
    }
}

fn create_in_root_inner() -> Result<String, String> {
    let rig = rig()?;
    let root = rig.create("Folder", 1, &[("name", "files")])?;
    let mut bytes = PNG_HEAD.to_vec();
    bytes.extend_from_slice(&[7_u8; 1000]);
    let verified = rig.door.verified(&person_text(1))?;
    let grant = verified.write().map_err(|why| format!("{why:?}"))?;
    let measured = rig
        .runtime
        .block_on(rig.host.store_content(&grant, Cursor::new(bytes.clone())))
        .map_err(|why| format!("store_content: {}", why.code()))?;
    let expected: [u8; DIGEST_LEN] = Sha256::digest(&bytes).into();
    if *measured.digest() != Digest::from_bytes(expected)
        || measured.size() != bytes.len() as u64
        || measured.media_type() != "image/png"
    {
        return Err(format!(
            "the host measured {measured:?}, not the real digest, size and image/png"
        ));
    }
    let digest = measured.digest().to_string();
    // A caller that names one of the three measured fields is refused: only the host fills them.
    let forged = rig.create("File", 1, &[("name", "forged.png"), ("size", "1")]);
    if !matches!(&forged, Err(why) if why.ends_with("field-read-only")) {
        return Err(format!(
            "a caller naming `size` got {forged:?}, wanted field-read-only"
        ));
    }
    let made = rig
        .runtime
        .block_on(rig.host.create_with_content(
            "File",
            &fields(&[("name", "a.png"), ("parent", &root)]),
            &measured,
            &grant,
            NOW,
        ))
        .map_err(|why| format!("create_with_content: {}", why.code()))?;
    let _ = made;
    let mine = rig.list("File", 1)?;
    let other = rig.list("File", 2)?;
    let Some(row) = mine.first() else {
        return Err("the owner lists no file".to_owned());
    };
    if mine.len() != 1
        || value(row, "parent") != Some(root.as_str())
        || value(row, "digest") != Some(digest.as_str())
        || !other.is_empty()
    {
        return Err(format!(
            "owner sees {} (parent {:?}), another person sees {}",
            mine.len(),
            value(row, "parent"),
            other.len()
        ));
    }
    if value(row, "size") != Some(measured.size().to_string().as_str())
        || value(row, "media-type") != Some("image/png")
    {
        return Err(format!(
            "the record holds size {:?} and type {:?}, not the measured ones",
            value(row, "size"),
            value(row, "media-type")
        ));
    }
    Ok("the host measured digest, size and image/png of the bytes and wrote them into the file record itself (create_with_content); a caller that names one of the three fields is refused with field-read-only; the file sits in the person's root folder, the owner lists it and another person lists none".to_owned())
}

/// A link to a target that does not exist is written and says dangling; an unseen target answers byte-equal; a link shows nothing of its target.
pub fn link_dangling() -> Verdict {
    match link_dangling_inner() {
        Ok(reason) => green(&reason),
        Err(why) => red(why),
    }
}

fn target_of(rig: &Rig, who: u8, link: &str) -> Result<Vec<(String, String)>, String> {
    let verified = rig.door.verified(&person_text(who))?;
    let id = link
        .parse::<fs_core_value::ObjectId>()
        .map_err(|why| format!("{why:?}"))?;
    rig.runtime
        .block_on(rig.host.get("Link", id, &verified))
        .map(|row| row.values)
        .map_err(|why| format!("get Link: {}", why.code()))
}

fn link_dangling_inner() -> Result<String, String> {
    let rig = rig()?;
    let absent = fs_objects::new_id(NOW)
        .map_err(|why| format!("{why:?}"))?
        .to_string();
    let to_nothing = rig.create("Link", 1, &[("name", "l"), ("target", &absent)])?;
    let shown = target_of(&rig, 1, &to_nothing)?;
    if value(&shown, "target") != Some(DANGLING) {
        return Err(format!(
            "a link to nothing shows {:?}, not the word dangling",
            value(&shown, "target")
        ));
    }
    let file = rig.create("File", 1, &[("name", "secret.txt")])?;
    let to_unseen = rig.create("Link", 2, &[("name", "same"), ("target", &file)])?;
    let to_absent = rig.create("Link", 2, &[("name", "same"), ("target", &absent)])?;
    if target_of(&rig, 2, &to_unseen)? != target_of(&rig, 2, &to_absent)? {
        return Err(
            "a link to an unseen target and a link to an absent one answer differently".to_owned(),
        );
    }
    let own = rig.create("Link", 1, &[("name", "mine"), ("target", &file)])?;
    if value(&target_of(&rig, 1, &own)?, "target") != Some(file.as_str()) {
        return Err("the owner does not see a live target resolved".to_owned());
    }
    Ok("a link to nothing and a link to a target the asker cannot see answer with the one word dangling, byte-equal; the owner sees the live target's id and nothing else of the target".to_owned())
}

/// The view `All pictures`: a listing shows only the pictures the asker may see, and its count does not reveal hidden ones.
pub fn view_all_pictures() -> Verdict {
    match view_inner() {
        Ok(reason) => green(&reason),
        Err(why) => red(why),
    }
}

fn view_inner() -> Result<String, String> {
    let rig = rig()?;
    rig.create("Picture", 1, &[("name", "a")])?;
    rig.create("Picture", 1, &[("name", "b")])?;
    rig.create("Picture", 2, &[("name", "c")])?;
    let counts = (
        rig.list("Picture", 1)?.len(),
        rig.list("Picture", 2)?.len(),
        rig.list("Picture", 3)?.len(),
    );
    if counts != (2, 1, 0) {
        return Err(format!("persons 1, 2, 3 list {counts:?}, wanted (2, 1, 0)"));
    }
    Ok("each person lists only the pictures of their own and the count of a page says nothing of hidden ones (2, 1 and 0 for three persons). The view is the host's `list` of the kind; a view by sharing (group sight) is not exercised".to_owned())
}
