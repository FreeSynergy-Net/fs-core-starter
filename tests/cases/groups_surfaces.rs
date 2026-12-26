//! Group `surfaces-`: ONE command written as a command line, a markdown link, an `<fs-object>`, a program file, a workflow step and an
//! MCP call must give the SAME Command request byte for byte, with names from the synonym catalog. The four readers that exist run for
//! real (they reuse the rows of the notations); the workflow step reader and the MCP reader do not exist, so their rows are red and no
//! fake stands in.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::runner::install::Install;
use crate::runner::notations;
use crate::runner::rows::{Row, not_wired};

/// The rows of the group.
pub const ROWS: [Row; 26] = [
    Row {
        id: "surfaces-command-line-program-file",
        check: crate::runner::rows::case5_same_bytes,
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
                "one list parameter with one item gives the same bytes in the command line, markdown link, `<fs-object>` and program file (needs fs-core-command 0.2.0 and the list readers of the format crates)",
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
                "a workflow step list gives the same bytes as the command line; a non-text item is refused (needs the workflow step reader (fs-core-format-workflow))",
            )
        },
    },
    Row {
        id: "surfaces-list-mcp-call",
        check: |_: &Install| {
            not_wired(
                "an MCP call list gives the same bytes as the command line; a non-text item is refused (needs the MCP reader (a format crate))",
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
                "the stamp over a command with a list verifies against a golden vector (needs fs-core-command 0.2.0 and the connector contract)",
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
                "the largest legal command, stamped, passes connector and door; one byte more is refused by encode (needs fs-core-command 0.2.0 and the door)",
            )
        },
    },
    Row {
        id: "surfaces-list-old-client",
        check: |_: &Install| {
            not_wired(
                "a 0.1 client talking to a 0.2 door gets the one equal refusal for an unknown version tag, never a parse panic (needs the connector side)",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-typed",
        check: |_: &Install| {
            not_wired(
                "a step argument written as a reference reaches the run as a `ContextRef`, never as text (needs the value crate and the workflow step reader (fs-core-format-workflow))",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-not-sniffed",
        check: |_: &Install| {
            not_wired(
                "a literal text `.input.x` in a step, a command line, a markdown link, an `<fs-object>`, a program file and an MCP call stays a literal everywhere (needs the workflow step reader and the format crates)",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-forward-refused",
        check: |_: &Install| {
            not_wired(
                "a reference to a later step, to the step itself or to a step that does not dominate the reading step is refused when the plan is read with `forward-reference` (needs the workflow plan check)",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-unresolved-refused",
        check: |_: &Install| {
            not_wired(
                "a reference to a missing input or answer field makes the run refuse with `unresolved-reference` naming step and field, never an empty text (needs the workflow run)",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-secret-refused",
        check: |_: &Install| {
            not_wired(
                "an answer field that holds a Secret never resolves into plain Command text: `secret-in-reference` unless the target parameter takes a secret through the secret port (needs the workflow run)",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-name-rule-both-ways",
        check: |_: &Install| {
            not_wired(
                "every step id the sheet accepts parses in `.step.<id>.x` and every `StepName` is a valid sheet step id (needs the value crate and the workflow sheet)",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-subject-text",
        check: |_: &Install| {
            not_wired(
                "`.subject` resolves to the object id text and `.subject.<field>` is refused, never read (needs the value crate and the workflow run)",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-only-in-value",
        check: |_: &Install| {
            not_wired(
                "a step whose mode, target or word is written as a reference is refused when the plan is read (needs the workflow step reader (fs-core-format-workflow) and the workflow plan check)",
            )
        },
    },
    Row {
        id: "surfaces-context-ref-one-spelling",
        check: |_: &Install| {
            not_wired(
                "`parse(text(r)) == r`, every accepted text is its own canonical form, and the bytes round trip with the golden vectors (needs the value crate 0.2.0)",
            )
        },
    },
];
