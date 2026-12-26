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
pub const ROWS: [Row; 17] = [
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
    Row {
        id: "surfaces-list-one-item-bytes",
        check: |_: &Install| {
            not_wired(
                "one list parameter with one item gives the same bytes in the command line, markdown link, `<fs-object>` and program file (needs fs-core-command 0.2.0 and the list readers of C10)",
            )
        },
    },
    Row {
        id: "surfaces-list-order-kept",
        check: |_: &Install| {
            not_wired(
                "the same items in two orders give two byte strings in every notation (needs fs-core-command 0.2.0)",
            )
        },
    },
    Row {
        id: "surfaces-list-empty-vs-absent",
        check: |_: &Install| {
            not_wired(
                "`programs.item=`, `programs = []` and `[]` give the empty list and differ from no parameter; an empty item and the empty occurrence next to items are refused in every notation (needs fs-core-command 0.2.0)",
            )
        },
    },
    Row {
        id: "surfaces-list-limits",
        check: |_: &Install| {
            not_wired(
                "an over-limit list (items, item bytes, total, whole command) is refused with the Command's code in every notation, never truncated; a list that fits the Command but not the link is refused in the text notation with a named code (needs fs-core-command 0.2.0)",
            )
        },
    },
    Row {
        id: "surfaces-list-workflow-step",
        check: |_: &Install| {
            not_wired(
                "a workflow step list gives the same bytes as the command line; a non-text item is refused (needs the workflow step reader of C12)",
            )
        },
    },
    Row {
        id: "surfaces-list-mcp-call",
        check: |_: &Install| {
            not_wired(
                "an MCP call list gives the same bytes as the command line; a non-text item is refused (needs the MCP reader of C10)",
            )
        },
    },
    Row {
        id: "surfaces-list-kind-mixed",
        check: |_: &Install| {
            not_wired(
                "a name given as a text and as a list is refused in every notation (needs fs-core-command 0.2.0)",
            )
        },
    },
    Row {
        id: "surfaces-list-stamp-vector",
        check: |_: &Install| {
            not_wired(
                "the stamp over a command with a list verifies against a golden vector (needs fs-core-command 0.2.0 and the contract of C1)",
            )
        },
    },
    Row {
        id: "surfaces-list-one-write-form",
        check: |_: &Install| {
            not_wired(
                "one canonical write form per notation: text to Command to text is stable (needs fs-core-command 0.2.0)",
            )
        },
    },
    Row {
        id: "surfaces-list-one-cap",
        check: |_: &Install| {
            not_wired(
                "the largest legal command, stamped, passes connector and door; one byte more is refused by encode (needs fs-core-command 0.2.0 and the door of C1)",
            )
        },
    },
    Row {
        id: "surfaces-list-old-client",
        check: |_: &Install| {
            not_wired(
                "a 0.1 client talking to a 0.2 door gets the one equal refusal for an unknown version tag, never a parse panic (needs the connector side of C1)",
            )
        },
    },
];
