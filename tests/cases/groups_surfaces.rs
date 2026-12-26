//! Group `surfaces-`: ONE command written as a command line, a markdown link, an `<fs-object>`, a program file, a workflow step and an
//! MCP call must give the SAME Command request byte for byte, with names from the synonym catalog. The four readers that exist run for
//! real (they reuse the rows of the notations); the workflow step reader and the MCP reader do not exist, so their rows are red and no
//! fake stands in.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::install::Install;
use crate::notations;
use crate::rows::{Row, not_wired};

/// The rows of the group.
pub const ROWS: [Row; 6] = [
    Row {
        id: "surfaces-command-line-program-file",
        check: crate::rows::case5_same_bytes,
    },
    Row {
        id: "surfaces-markdown-link",
        check: |_| notations::markdown(),
    },
    Row {
        id: "surfaces-fs-object",
        check: |_| notations::html(),
    },
    Row {
        id: "surfaces-workflow-step",
        check: |_: &Install| {
            not_wired(
                "reader of a workflow step: a step of a workflow gives the same Command bytes as the command line",
            )
        },
    },
    Row {
        id: "surfaces-mcp-call",
        check: |_: &Install| {
            not_wired(
                "reader of an MCP call: a tool call gives the same Command bytes as the command line",
            )
        },
    },
    Row {
        id: "surfaces-synonym-names",
        check: |_: &Install| {
            not_wired(
                "synonym catalog in the format reader: a standard name such as createItem resolves to the canonical word and gives the same bytes in all six surfaces (no code yet)",
            )
        },
    },
];
