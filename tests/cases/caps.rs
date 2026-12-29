//! The rows of the cap of a command: the largest legal command, stamped by the real minter, goes through the call layout, the frame and the real
//! door client; a command one byte over the cap is refused where it is built, and bytes of another version are read by no layer.
//!
//! The stamp here is the stamp of a person (the test door stamps a person, not the bytes of a command), so the row proves that the largest
//! message fits every layer and that the stamp verifies, not a signature over the command.
//!
//! Pattern: Table of rows - one function per row.

use std::ffi::OsStr;

use fs_core_command::{
    Command, CommandError, MAX_COMMAND_BYTES, Param, ParamList, ParamName, decode, encode,
};
use fs_connection_local::Message;
use fs_connection_local::frame::{MAX_FRAME, read_frame, write_frame};
use fs_core_door_wiring_kit::TestDoor;
use fs_core_starter::Request;

use crate::runner::install::scratch;
use crate::runner::rows::{Verdict, green, red};
use crate::runner::support::arguments;

/// A command of the bounds' full width: three full lists and text parameters that together hold `text_bytes`.
fn command_of(text_bytes: usize) -> Result<Command, CommandError> {
    let request = Request::parse(
        OsStr::new("fs-core-starter"),
        &arguments(&["--act", "fs:tasks.sync"]),
    )
    .expect("a plain act");
    let base = request.command();
    let mut params = Vec::new();
    for name in ["l1", "l2", "l3"] {
        let items = (0..64).map(|_| "x".repeat(256)).collect();
        params.push((
            ParamName::parse(name).expect("a name"),
            Param::List(ParamList::new(items).expect("a full list")),
        ));
    }
    let mut left = text_bytes;
    for index in 0..29 {
        let take = left.min(1024);
        left -= take;
        params.push((
            ParamName::parse(&format!("t{index}")).expect("a name"),
            Param::Text("y".repeat(take)),
        ));
    }
    Command::new(base.mode(), base.target().clone(), params)
}

/// The most text bytes a command of that width can hold.
fn widest() -> Result<(usize, Command), String> {
    let (mut low, mut high) = (0, 29 * 1024);
    if command_of(low).is_err() {
        return Err("even the full lists alone are over the cap".to_owned());
    }
    while low < high {
        let middle = (low + high).div_ceil(2);
        if command_of(middle).is_ok() {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    command_of(low)
        .map(|command| (low, command))
        .map_err(|why| format!("{why:?}"))
}

/// The largest legal command, stamped, passes the layout, the frame and the real client; one byte more is refused where it is built.
pub fn one_cap() -> Verdict {
    let (text_bytes, command) = match widest() {
        Ok(found) => found,
        Err(why) => return red(why),
    };
    match command_of(text_bytes + 1) {
        Err(CommandError::CommandTooLarge) => {}
        other => {
            return red(format!(
                "one byte more was not refused with CommandTooLarge: {:?}",
                other.map(|_| ())
            ));
        }
    }
    let body = match encode(&command) {
        Ok(bytes) => bytes,
        Err(why) => {
            return red(format!(
                "the largest legal command was not encoded: {why:?}"
            ));
        }
    };
    if body.len() > MAX_COMMAND_BYTES {
        return red(format!(
            "the largest command is {} bytes, over the cap {MAX_COMMAND_BYTES}",
            body.len()
        ));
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
    let stamp = match door.stamp_for("person:a") {
        Ok(stamp) => stamp,
        Err(why) => return red(format!("the minter refused: {why}")),
    };
    let message = Message {
        stamp: Some(stamp),
        body: body.clone(),
    };
    let bytes = message.to_bytes();
    if bytes.len() > MAX_FRAME {
        return red("the largest command with its stamp does not fit the frame".to_owned());
    }
    let mut wire = Vec::new();
    if let Err(why) = write_frame(&mut wire, &bytes) {
        return red(format!("the frame refused the largest message: {why:?}"));
    }
    let read = match read_frame(&mut std::io::Cursor::new(wire)) {
        Ok(read) => read,
        Err(why) => return red(format!("the frame could not be read back: {why:?}")),
    };
    let Some(back) = Message::from_bytes(&read) else {
        return red("the layout did not read the largest message back".to_owned());
    };
    if back.body != body {
        return red("the body changed on the way".to_owned());
    }
    match door
        .client()
        .verify(&TestDoor::facts(), back.stamp.as_ref())
    {
        Ok(_) => green(&format!(
            "the largest legal command ({} bytes of {MAX_COMMAND_BYTES}) with a real stamp passes the layout, the frame and the real client; one byte more is refused with CommandTooLarge where it is built",
            body.len()
        )),
        Err(why) => red(format!(
            "the real client refused the stamp of the largest message: {why:?}"
        )),
    }
}

/// Bytes of another version are read by no layer: the connector layout, and the command decode with the same refusal for every unknown tag.
pub fn old_client() -> Verdict {
    if Message::from_bytes(&[2, 0, 0]).is_some() {
        return red("the call layout read a client of another layout".to_owned());
    }
    let command = match command_of(0) {
        Ok(command) => command,
        Err(why) => return red(format!("{why:?}")),
    };
    let Ok(mut bytes) = encode(&command) else {
        return red("the command was not encoded".to_owned());
    };
    let own = bytes[0];
    let mut refusals = Vec::new();
    for tag in [0_u8, own.wrapping_add(1), 9, 255] {
        bytes[0] = tag;
        match decode(&bytes) {
            Err(why) => refusals.push(why),
            Ok(_) => return red(format!("the decode read bytes with the version tag {tag}")),
        }
    }
    if refusals.windows(2).any(|pair| pair[0] != pair[1]) {
        return red("the unknown version tags did not get one equal refusal".to_owned());
    }
    green(&format!(
        "a client of another layout is not read by the call layout, and the command bytes with an unknown version tag (own tag {own}) get one equal refusal from the decode, never a panic"
    ))
}

/// The golden frame of a call whose command carries a list: the real client verifies the stamp, the command reads back with its list in
/// order, and the same command made here has exactly the bytes of the frame body.
pub fn stamp_vector() -> Verdict {
    let frame = fs_core_door_wiring_kit::golden_list_frame();
    let read = match fs_core_door_wiring_kit::verify_golden_list_frame(&frame) {
        Ok(command) => command,
        Err(why) => return red(format!("the golden frame was not verified: {why}")),
    };
    let params = read.params();
    match params.iter().find(|(name, _)| name.as_str() == "tags") {
        Some((_, Param::List(list))) if list.items() == ["b", "a", "c d"] => {}
        other => return red(format!("the list did not read back in order: {other:?}")),
    }
    let own = match Command::new(
        read.mode(),
        read.target().clone(),
        vec![
            (
                ParamName::parse("tags").expect("a name"),
                Param::List(
                    ParamList::new(vec!["b".to_owned(), "a".to_owned(), "c d".to_owned()])
                        .expect("a list"),
                ),
            ),
            (
                ParamName::parse("title").expect("a name"),
                Param::Text("hello".to_owned()),
            ),
        ],
    ) {
        Ok(command) => command,
        Err(why) => return red(format!("the command was not made here: {why:?}")),
    };
    let Some(message) = Message::from_bytes(&frame) else {
        return red("the call layout did not read the golden frame".to_owned());
    };
    match encode(&own) {
        Ok(bytes) if bytes == message.body => green(
            "the golden frame verifies with the real client, its list reads back in order (b, a, c d), and the same command made here has exactly the bytes of the frame body",
        ),
        Ok(_) => red("the command made here has other bytes than the golden frame body".to_owned()),
        Err(why) => red(format!("the command made here was not encoded: {why:?}")),
    }
}
