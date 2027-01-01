//! The second window "Runs": hand-made run rows in the shape of `fs_workflow_starter::RunRow` (C9, head 6af0792d: a run is a row with
//! workflow, who started it, the state and its steps). The crate of C9 is NOT wired into the starter yet (its path dependencies reach
//! workflow crates the patch table does not carry), so `RunRow` is mirrored here by a local struct; the wiring is a card. A code (state,
//! result kind) is shown as its code word: no text-object source exists in this demo to turn it into a text of the language.
//!
//! Pattern: Fixture builder - rows in, one list description and one page of records out (one item per run, further items for its steps).

use std::fmt::Write;

/// The form of the run records.
pub const FORM: &str = "urn:fs:form:run";

/// A step of a run (mirror of `StepLine`).
pub struct StepLine {
    /// 1-based position.
    pub position: u32,
    /// The module called.
    pub module: &'static str,
    /// The word called.
    pub word: &'static str,
    /// The kind of the result, as a code word.
    pub result: &'static str,
}

/// A run (mirror of `RunRow`).
pub struct RunRow {
    /// The workflow that ran.
    pub workflow: &'static str,
    /// Who started it.
    pub started_by: &'static str,
    /// The state, as a code word.
    pub state: &'static str,
    /// The steps in order.
    pub steps: Vec<StepLine>,
}

const fn step(
    position: u32,
    module: &'static str,
    word: &'static str,
    result: &'static str,
) -> StepLine {
    StepLine {
        position,
        module,
        word,
        result,
    }
}

/// The four hand-made runs (SAMPLE DATA, like the tests of C9's read model).
pub fn sample_runs() -> Vec<RunRow> {
    vec![
        RunRow {
            workflow: "new-task",
            started_by: "person:a",
            state: "done",
            steps: vec![step(1, "tasks", "create", "object")],
        },
        RunRow {
            workflow: "invite-guest",
            started_by: "person:b",
            state: "refused",
            steps: vec![
                step(1, "tasks", "create", "refused: word-unknown"),
                step(2, "tasks", "link", "not-sent: wire-closed"),
            ],
        },
        RunRow {
            workflow: "make-token",
            started_by: "person:a",
            state: "done",
            steps: vec![
                step(1, "tasks", "read", "output: number"),
                step(2, "tasks", "token", "secret-withheld"),
            ],
        },
        RunRow {
            workflow: "copy-task",
            started_by: "person:c",
            state: "running",
            steps: vec![step(1, "tasks", "read", "record")],
        },
    ]
}

/// The page of records: one record per run ("<workflow> by <started_by>: <state>"), then one per step ("1 <module>.<word>: <result>").
pub fn page(runs: &[RunRow]) -> String {
    let mut page = String::from("secret = []\n");
    for (number, run) in runs.iter().enumerate() {
        let title = format!("{} by {}: {}", run.workflow, run.started_by, run.state);
        let _ = write!(
            page,
            "\n[[record]]\nid = \"{}\"\ntitle = \"{title}\"\n",
            id(number, 0)
        );
        for line in &run.steps {
            let title = format!(
                "{} {}.{}: {}",
                line.position, line.module, line.word, line.result
            );
            let _ = write!(
                page,
                "\n[[record]]\nid = \"{}\"\ntitle = \"  {title}\"\n",
                id(number + 1, line.position)
            );
        }
    }
    page
}

/// A record id that differs per run and step.
fn id(run: usize, step: u32) -> String {
    format!("urn:uuid:0190a000-0000-7000-8000-0000000d{run:02x}{step:02x}")
}

/// The description of the window: one list over the run source, no menu, no action (the rows are read only).
pub const DESCRIPTION: &str = r#"
schema = 4
kind = "frontend"
id = "demo-runs"
extends = "net.freesynergy.Runs"
title = "runs-title"

[[source]]
elem = "source:1"
n = 1
contract = "runs@>=0.0.1, <0.2.0"
type = "Run"
scope = "all"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/runs"
at = "runs"
block = "list"
source = 1
title = "runs-heading"

[[page.place.bind]]
elem = "bind:runs/1"
slot = "label"
nth = 0
field = "title"
role = "display"

[[message]]
elem = "message:title"
key = "runs-title"
lang = "en"
text = "Runs"

[[message]]
elem = "message:heading"
key = "runs-heading"
lang = "en"
text = "Runs (SAMPLE DATA)"
"#;
