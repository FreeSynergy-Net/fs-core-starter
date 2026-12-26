//! Group `decision-`: a condition of a workflow is a call to a declared operator that returns an outcome (yes, no with a reason code, nothing, not yet). Every
//! row is red and names the part that is not wired; no row is faked.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::runner::install::Install;
use crate::runner::rows::{Row, not_wired};

/// The rows of the group.
pub const ROWS: [Row; 10] = [
    Row {
        id: "decision-only-declared-operators-steer",
        check: |_: &Install| {
            not_wired(
                "a `switch` that names a word whose sheet does not declare an outcome is refused when the plan is read with `not-an-operator`, so an ordinary output `yes` never steers a run (needs the workflow plan check and the sheet declaration)",
            )
        },
    },
    Row {
        id: "decision-operator-call-reads-outcome",
        check: |_: &Install| {
            not_wired(
                "a call to a declared operator answers `Output` with the outcome text and the run reads it with `Outcome::parse` (needs the outcome value and the workflow run)",
            )
        },
    },
    Row {
        id: "decision-unreadable-is-refused",
        check: |_: &Install| {
            not_wired(
                "an operator answer that is not a canonical outcome makes the run refuse with `outcome-unreadable`, never `Yes` (needs the outcome value and the workflow run)",
            )
        },
    },
    Row {
        id: "decision-notyet-waits",
        check: |_: &Install| {
            not_wired(
                "a `NotYet` outcome makes the run wait and re-ask on the trigger the workflow declares (needs the workflow run)",
            )
        },
    },
    Row {
        id: "decision-reason-is-a-code",
        check: |_: &Install| {
            not_wired(
                "a `No` outcome carries a reason code word only, never a sentence or a value of the asked object (needs the outcome value)",
            )
        },
    },
    Row {
        id: "decision-outcome-bytes-in-record",
        check: |_: &Install| {
            not_wired(
                "the run record stores the canonical outcome bytes, and a replay or an audit never calls the operator again (needs the run record of the object host)",
            )
        },
    },
    Row {
        id: "decision-actor-recorded-and-ai-gated",
        check: |_: &Install| {
            not_wired(
                "the run record names the actor of the operator, and an AI-served operator at a gate is refused with `actor-not-allowed` unless the gate's sheet allows it (needs the run record and the door)",
            )
        },
    },
    Row {
        id: "decision-switch-is-total",
        check: |_: &Install| {
            not_wired(
                "a switch over an outcome names a step for each of the four kinds or one explicit `otherwise`; a workflow with a missing kind is refused when it loads with `switch-incomplete`, never a fall-through at run time (needs the workflow plan check)",
            )
        },
    },
    Row {
        id: "decision-notyet-is-bounded",
        check: |_: &Install| {
            not_wired(
                "a `NotYet` outcome waits only up to the limit the workflow declares (a count or a period as data); past it the run takes the step the workflow names for that case, never waiting forever (needs the workflow run)",
            )
        },
    },
    Row {
        id: "decision-yes-id-gives-no-right",
        check: |_: &Install| {
            not_wired(
                "a `Yes` object id gives the run no right: a later step that uses the id is checked with the run actor's own sight like any reference (needs the workflow run and the door)",
            )
        },
    },
];
