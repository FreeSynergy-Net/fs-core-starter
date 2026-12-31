//! One window per program: the first start serves `<runtime dir>/<program>.window.sock`, a second start of the same program connects, hands
//! over its words and ends.
//!
//! The schema is `instance.capnp` of the contract: `open(words) -> accepted`. One request and one answer per connection, each one frame of
//! the connector (`fs-connection-local`), the message a plain Cap'n Proto message ([`wire`]); no RPC runtime. The runtime folder must be
//! private (`fs-core-os`), the socket is made, connected to and removed through the open handle of that folder, and a peer of another
//! user is refused.
//!
//! Pattern: Active Object with RAII (see [`Serving`]).

mod claim;
mod serving;
mod wire;

pub use claim::{Cause, Check, Claim, SOCKET_SUFFIX, claim};
pub(crate) use claim::{claim_in, open_runtime};
pub use serving::{Serving, queue, serve_one};
pub use wire::{MAX_WORD_BYTES, MAX_WORDS, answered, request};
