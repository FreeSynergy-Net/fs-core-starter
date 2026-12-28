//! The files rows over the real object host that read: a link that may dangle and never shows its target, and a listing that shows only what
//! the asker may see.
//!
//! Pattern: Table of rows - one function per row; the scaffolding is in `files_rig.rs`.

use fs_core_object_host::DANGLING;

use crate::runner::files_rig::{NOW, Rig, rig, value};
use crate::runner::records_host::person_text;
use crate::runner::rows::{Verdict, green, red};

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
