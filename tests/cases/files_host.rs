//! The files row over the real object host: a file made in the root folder with its bytes behind the content seam (size, digest and media type
//! MEASURED by the host and written into the record by the host itself).
//!
//! Pattern: Table of rows - one function per row; the scaffolding is in `files_rig.rs`.

use std::io::Cursor;

use fs_core_value::{DIGEST_LEN, Digest};
use sha2::{Digest as _, Sha256};

use crate::runner::files_rig::{NOW, PNG_HEAD, fields, rig, value};
use crate::runner::records_host::person_text;
use crate::runner::rows::{Verdict, green, red};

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
