//! The rows of a tree on a linux disk over the real object host: names that differ only in case both exist, the composed and the decomposed
//! spelling of one name are two names, and a member does not move between trees of different name formats.
//!
//! Pattern: Table of rows - one function per row; the scaffolding is in `files_tree_rig.rs`.

use fs_core_format_path::PathFormat;

use crate::runner::files_tree_rig::{rig, verdict};
use crate::runner::rows::Verdict;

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
