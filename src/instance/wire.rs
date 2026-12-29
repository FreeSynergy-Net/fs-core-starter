//! The two messages of the instance socket and their bounds.
//!
//! Pattern: Value Object (codec) - `open(words) -> accepted` of `instance.capnp` as plain Cap'n Proto messages; the reader refuses
//! more than [`MAX_WORDS`] words and any word over [`MAX_WORD_BYTES`] bytes.

use capnp::message::{Builder, ReaderOptions};
use fs_connection_local_contract::instance_capnp::instance::{open_params, open_results};

/// The most words one hand-over may carry.
pub const MAX_WORDS: u32 = 64;
/// The most bytes of one word.
pub const MAX_WORD_BYTES: usize = 4096;

/// The bytes of a request that hands `words` over.
#[must_use]
pub fn request(words: &[String]) -> Vec<u8> {
    let mut message = Builder::new_default();
    let mut list = message
        .init_root::<open_params::Builder<'_>>()
        .init_words(u32::try_from(words.len()).unwrap_or(u32::MAX));
    for (at, word) in (0..).zip(words) {
        list.set(at, word.as_str());
    }
    let mut bytes = Vec::new();
    // writing into a vector cannot fail
    let _ = capnp::serialize::write_message(&mut bytes, &message);
    bytes
}

pub(super) fn reply(accepted: bool) -> Vec<u8> {
    let mut message = Builder::new_default();
    message
        .init_root::<open_results::Builder<'_>>()
        .set_accepted(accepted);
    let mut bytes = Vec::new();
    let _ = capnp::serialize::write_message(&mut bytes, &message);
    bytes
}

/// The words of a request, or `None` when it is no request or over a bound.
pub(super) fn words_of(bytes: &[u8]) -> Option<Vec<String>> {
    let message = capnp::serialize::read_message(&mut &bytes[..], ReaderOptions::new()).ok()?;
    let list = message
        .get_root::<open_params::Reader<'_>>()
        .ok()?
        .get_words()
        .ok()?;
    if list.len() > MAX_WORDS {
        return None;
    }
    let mut words = Vec::new();
    for word in list {
        let word = word.ok()?.to_str().ok()?;
        if word.len() > MAX_WORD_BYTES {
            return None;
        }
        words.push(word.to_owned());
    }
    Some(words)
}

/// Whether a reply says `accepted`; anything that is no reply is a no.
#[must_use]
pub fn answered(bytes: &[u8]) -> bool {
    capnp::serialize::read_message(&mut &bytes[..], ReaderOptions::new())
        .ok()
        .and_then(|message| {
            message
                .get_root::<open_results::Reader<'_>>()
                .ok()
                .map(open_results::Reader::get_accepted)
        })
        .unwrap_or(false)
}
