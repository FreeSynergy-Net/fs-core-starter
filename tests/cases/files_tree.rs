//! The tree rows of the files over the real object host: one parent per member and no folder below itself, one name under the strictest
//! comparison of a person's tree (also for two creates at once), and a deleted folder that takes its whole subtree to the trash.
//!
//! Pattern: Table of rows - one function per row; the scaffolding is in `files_tree_rig.rs`.

use std::sync::Arc;

use crate::runner::files_tree_rig::{NOW, rig, verdict};
use crate::runner::records_host::person_text;
use crate::runner::rows::Verdict;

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
