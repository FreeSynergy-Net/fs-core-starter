//! The rows of the door stamp: a stamp the real minter makes for a person is accepted by the real door client, and a changed byte is refused.
//!
//! The door is the miniature `TestDoor` of the door wiring kit: the REAL minter, the REAL client and the real key file rule; only the
//! decision is a fixed yes, because the row proves the stamp, not the rights. The starter does not hold a door client yet, so this proves
//! the stamp source and its check, not the starter's use of it.
//!
//! Pattern: Table of rows - one function per row.

use fs_core_door_wiring_kit::TestDoor;

use crate::runner::install::scratch;
use crate::runner::rows::{Verdict, green, red};

/// A real stamp of a person is accepted by the real client with the person as its caller, and a changed byte is refused.
pub fn stamp_of_person(person: &str) -> Verdict {
    if let Some(why) = kit_is_not_a_normal_dependency() {
        return red(why);
    }
    let folder = scratch();
    if let Err(why) = std::fs::set_permissions(
        folder.path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    ) {
        return red(format!("the private folder could not be made: {why}"));
    }
    let door = match TestDoor::new(folder.path(), "host-cases") {
        Ok(door) => door,
        Err(why) => return red(format!("the test door did not start: {why}")),
    };
    let mut stamp = match door.stamp_for(person) {
        Ok(stamp) => stamp,
        Err(why) => return red(format!("the minter refused: {why}")),
    };
    match door.client().verify(&TestDoor::facts(), Some(&stamp)) {
        Ok(verified) if verified.stamp().caller().canonical() == person => {}
        Ok(_) => return red("the client accepted the stamp for another caller".to_owned()),
        Err(why) => return red(format!("the real client refused a real stamp: {why:?}")),
    }
    if let Some(last) = stamp.bytes.last_mut() {
        *last ^= 1;
    }
    if door
        .client()
        .verify(&TestDoor::facts(), Some(&stamp))
        .is_ok()
    {
        return red("the client accepted a stamp with a changed byte".to_owned());
    }
    green(
        "real minter, real client: the stamp of the person is accepted, a changed byte is refused (decision is a fixed yes)",
    )
}

/// The test door decides yes for everyone, so the starter may hold its crate only under `[dev-dependencies]`.
fn kit_is_not_a_normal_dependency() -> Option<String> {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).ok()?;
    let mut section = "";
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            section = line;
        } else if line.starts_with("fs-core-door-wiring-kit") && section != "[dev-dependencies]" {
            return Some(format!(
                "the test door crate is listed under {section}, not under [dev-dependencies]"
            ));
        }
    }
    None
}
