//! The tree rows of the files over the real object host: one parent per member and no folder below itself, one name under the strictest
//! comparison of a person's tree (also for two creates at once), and a deleted folder that takes its whole subtree to the trash and brings it back.
//!
//! The door is built from its real parts (see `records_host.rs`). The kinds Folder and File are declared here as typed tables with the host's
//! member spec (parent, compare key, format), as the host's own rows do. The only name format that exists today is `Portable`, so the row of
//! the linux disk stays red.
//!
//! Pattern: Table of rows - one function per row.

use std::sync::Arc;

use fs_core_format_path::PathFormat;
use fs_core_object_host::{KindData, MemberSpec, ObjectHost};
use fs_core_value::ObjectId;
use fs_objects::spec::Logical::{Ref, Text};
use fs_objects::{Col, Domain, Step, Store, Table};

use crate::runner::records_host::{Door, door, person_text};
use crate::runner::rows::{Verdict, green, red};

const NOW: i64 = 1_794_823_200_000;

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

struct Rig {
    runtime: tokio::runtime::Runtime,
    host: Arc<ObjectHost>,
    door: Door,
}

fn rig() -> Result<Rig, String> {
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
    fn root(&self, name: &str) -> Result<ObjectId, String> {
        self.root_of(name, PathFormat::Portable)
    }

    /// A root folder of person 1; the name format of its tree is fixed here.
    fn root_of(&self, name: &str, format: PathFormat) -> Result<ObjectId, String> {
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
    fn make(&self, kind: &str, parent: ObjectId, name: &str) -> Result<ObjectId, String> {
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

    fn names(&self, kind: &str, parent: ObjectId) -> Result<Vec<String>, String> {
        let verified = self.door.verified(&person_text(1))?;
        self.runtime
            .block_on(self.host.members(kind, Some(parent), &verified, None, 100))
            .map(|page| page.members.into_iter().map(|m| m.name).collect())
            .map_err(|why| why.code().to_owned())
    }

    /// Moves member `id` (revision `expect`) of `kind` into `parent`; the code of the refusal on failure.
    fn move_to(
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

fn verdict(result: Result<String, String>) -> Verdict {
    match result {
        Ok(reason) => green(&reason),
        Err(why) => red(why),
    }
}

/// A file moves into a folder with one write that changes its one parent; a folder below itself or a root is refused.
pub fn move_into_folder() -> Verdict {
    verdict(move_inner())
}

fn move_inner() -> Result<String, String> {
    let rig = rig()?;
    let root = rig.root("r")?;
    let a = rig.make("Folder", root, "a")?;
    let b = rig.make("Folder", a, "b")?;
    let c = rig.make("Folder", root, "c")?;
    let file = rig.make("File", a, "f.txt")?;
    rig.move_to("File", file, 1, c)?;
    if !rig.names("File", a)?.is_empty() || rig.names("File", c)? != ["f.txt"] {
        return Err("after the move the file is not in exactly one folder".to_owned());
    }
    for (what, got, want) in [
        (
            "a folder into itself",
            rig.move_to("Folder", a, 1, a),
            "move-cycle",
        ),
        (
            "a folder below itself",
            rig.move_to("Folder", a, 1, b),
            "move-cycle",
        ),
        (
            "a root",
            rig.move_to("Folder", root, 1, c),
            "root-cannot-move",
        ),
    ] {
        if got != Err(want.to_owned()) {
            return Err(format!("{what}: {got:?}, wanted {want}"));
        }
    }
    Ok("a file moved from one folder to another in one write and is in exactly one folder; a folder into itself or below itself gives move-cycle, a root cannot move".to_owned())
}

/// Two names that differ only in case or in the Unicode form are one name in a tree; two creates at once give one success and one refusal.
pub fn name_collision_portable() -> Verdict {
    verdict(collision_inner())
}

fn collision_inner() -> Result<String, String> {
    let rig = rig()?;
    let root = rig.root("p")?;
    rig.make("File", root, "Readme.md")?;
    let case = rig.make("File", root, "README.MD");
    let composed = rig.make("File", root, "caf\u{e9}.txt");
    let decomposed = rig.make("File", root, "cafe\u{301}.txt");
    if case != Err("name-taken".to_owned()) {
        return Err(format!(
            "a name that differs in case only gave {case:?}, wanted name-taken"
        ));
    }
    if composed.is_err() || decomposed != Err("name-taken".to_owned()) {
        return Err(format!(
            "the two Unicode forms gave {composed:?} and {decomposed:?}, wanted success and name-taken"
        ));
    }
    // Two creates of the same new name at once, on separate threads.
    let gate = Arc::new(tokio::sync::Barrier::new(2));
    let results = rig.runtime.block_on(async {
        let mut tasks = Vec::new();
        for _ in 0..2 {
            let (host, gate) = (Arc::clone(&rig.host), Arc::clone(&gate));
            let verified = rig.door.verified(&person_text(1));
            tasks.push(tokio::spawn(async move {
                let verified = verified?;
                let grant = verified.write().map_err(|why| format!("{why:?}"))?;
                gate.wait().await;
                host.member_create("File", Some(root), "Same.txt", None, &[], &grant, NOW)
                    .await
                    .map(|_| ())
                    .map_err(|why| why.code().to_owned())
            }));
        }
        let mut out = Vec::new();
        for task in tasks {
            out.push(task.await.map_err(|why| format!("{why}"))?);
        }
        Ok::<_, String>(out)
    })?;
    let wins = results.iter().filter(|r| r.is_ok()).count();
    let taken = results
        .iter()
        .filter(|r| **r == Err("name-taken".to_owned()))
        .count();
    if wins != 1 || taken != 1 {
        return Err(format!(
            "two creates at once gave {results:?}, wanted one success and one name-taken"
        ));
    }
    Ok("a name differing only in case, and the decomposed form of an accented name, are refused with name-taken; two creates of one name at once give one success and one name-taken".to_owned())
}

/// A deleted folder takes its whole subtree to the trash; its name stays taken while it is there; a restore brings everything back.
pub fn delete_directory_to_trash() -> Verdict {
    verdict(trash_inner())
}

fn trash_inner() -> Result<String, String> {
    let rig = rig()?;
    let root = rig.root("r")?;
    let a = rig.make("Folder", root, "a")?;
    rig.make("Folder", a, "b")?;
    rig.make("File", a, "f.txt")?;
    let verified = rig.door.verified(&person_text(1))?;
    let grant = verified.write().map_err(|why| format!("{why:?}"))?;
    rig.runtime
        .block_on(rig.host.delete("Folder", a, 1, &grant, NOW))
        .map_err(|why| format!("delete: {}", why.code()))?;
    if rig.names("Folder", a) != Err("record-unseen".to_owned())
        || rig.make("Folder", a, "z") != Err("record-unseen".to_owned())
    {
        return Err("the subtree of a trashed folder is still reachable".to_owned());
    }
    if !rig.names("Folder", root)?.is_empty() {
        return Err("the trashed folder is still listed in its parent".to_owned());
    }
    let taken = rig.make("File", root, "A");
    if taken != Err("name-in-trash".to_owned()) {
        return Err(format!(
            "a new name equal to a trashed one gave {taken:?}, wanted name-in-trash"
        ));
    }
    rig.runtime
        .block_on(rig.host.restore("Folder", a, &grant, NOW))
        .map_err(|why| format!("restore: {}", why.code()))?;
    if rig.names("Folder", a)? != ["b"] || rig.names("File", a)? != ["f.txt"] {
        return Err("the subtree did not come back".to_owned());
    }
    if rig.make("File", root, "A") != Err("name-taken".to_owned()) {
        return Err("after the restore the name is not taken again".to_owned());
    }
    Ok("deleting a folder hides the folder and everything below it; its name stays held (name-in-trash) so nothing is overwritten and no name is invented; the restore brings back the subfolder and the file under the same parent".to_owned())
}

/// A tree on a linux disk keeps exact names: two names that differ only in case both exist; the stricter rule of a portable tree refuses a
/// move of such a member into it when its name is taken there, and refuses any move between trees of different formats.
pub fn name_collision_linux() -> Verdict {
    verdict(linux_inner())
}

fn linux_inner() -> Result<String, String> {
    let rig = rig()?;
    let linux = rig.root_of("disk", PathFormat::Linux)?;
    let upper = rig.make("File", linux, "Report")?;
    rig.make("File", linux, "report")?;
    let mut found = rig.names("File", linux)?;
    found.sort();
    if found != ["Report", "report"] {
        return Err(format!(
            "a linux tree lists {found:?}, wanted both Report and report"
        ));
    }
    let portable = rig.root_of("shared", PathFormat::Portable)?;
    rig.make("File", portable, "report")?;
    let into = rig.move_to("File", upper, 1, portable);
    if into != Err("format-differs".to_owned()) {
        return Err(format!(
            "a move from a linux tree into a portable one gave {into:?}, wanted format-differs"
        ));
    }
    let same = rig.make("File", portable, "REPORT");
    if same != Err("name-taken".to_owned()) {
        return Err(format!(
            "the portable tree gave {same:?} for REPORT beside report, wanted name-taken"
        ));
    }
    Ok("in a tree whose root says Linux the names Report and report are two names and both exist; the portable tree keeps them as one name, and a member does not move between the two formats (format-differs): the stricter rule is not bypassed by a move".to_owned())
}

/// In a linux tree the composed and the decomposed spelling of one name are two names: the host keeps both as written and only the compare
/// key is normalised; a tree that holds the pair is reported as a collision naming both, never hidden.
pub fn name_linux_keeps_both_forms() -> Verdict {
    verdict(both_forms_inner())
}

fn both_forms_inner() -> Result<String, String> {
    let rig = rig()?;
    let linux = rig.root_of("disk", PathFormat::Linux)?;
    let composed = rig.make("File", linux, "caf\u{e9}");
    let decomposed = rig.make("File", linux, "cafe\u{301}");
    if composed.is_err() || decomposed.is_err() {
        return Err(format!(
            "the composed and the decomposed form gave {composed:?} and {decomposed:?}: the host stores every name in NFC whatever the format, so the second form of one name is refused as taken; wanted both kept as written and the pair reported as a collision"
        ));
    }
    let mut found = rig.names("File", linux)?;
    found.sort();
    if found != ["cafe\u{301}", "caf\u{e9}"] {
        return Err(format!(
            "the linux tree lists {found:?}, not both spellings as written"
        ));
    }
    Ok("a linux tree keeps the composed and the decomposed spelling of one name as two names, stored as written".to_owned())
}
