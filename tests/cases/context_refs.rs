//! The rows of the context reference: the workflow step reader reads a reference column as a typed `ContextRef` and a literal column as text,
//! and the plan reader refuses what must not read. The proofs call the real reader crate of the workflow module (`fs-workflow-runner`).
//!
//! The run-side rules (a missing answer field, a secret, a subject read) are proven by the runner's own rows, which need a wire; the rows
//! here that still name such a clause or a notation that is not built stay red and say which clause.
//!
//! Pattern: Table of rows - one function per row.

use fs_core_command::{ParamName, WorkflowName};
use fs_core_value::{CheckedName as _, CommandWord, ContextRef, ModuleName};
use fs_workflow_runner::{
    ArgumentRow, FlowRow, PlanRows, ReadRefused, SourceRow, StepRow, plan_from_rows,
    source_from_columns,
};

use crate::runner::rows::{Verdict, green, red};

/// A reference column is read as the typed `ContextRef` of its root, a literal column as text, never the other way round.
pub fn typed() -> Verdict {
    for text in [".subject", ".input.title", ".step.make.id"] {
        match source_from_columns(None, Some(text)) {
            Ok(SourceRow::Context(reference)) if reference.text() == text => {}
            other => {
                return red(format!(
                    "`{text}` was not read as the typed reference: {other:?}"
                ));
            }
        }
    }
    match source_from_columns(Some(".input.title"), None) {
        Ok(SourceRow::Literal(text)) if text == ".input.title" => {}
        other => {
            return red(format!(
                "a literal that looks like a reference was read as {other:?}"
            ));
        }
    }
    green(
        "the reference column gives a typed ContextRef (subject, input, step) and the literal column keeps the text, through the real step reader",
    )
}

fn step(id: &str, flow: FlowRow) -> Result<StepRow, String> {
    Ok(StepRow {
        id: id.to_owned(),
        task: "call".to_owned(),
        module: Some(ModuleName::parse("notes").map_err(|why| format!("{why:?}"))?),
        word: Some(CommandWord::parse("create").map_err(|why| format!("{why:?}"))?),
        flow,
    })
}

fn plan_rows(reader: &str, reference: &str) -> Result<PlanRows, String> {
    Ok(PlanRows {
        name: WorkflowName::parse("object.create").map_err(|why| format!("{why:?}"))?,
        program: None,
        steps: vec![
            step("first", FlowRow::Continue)?,
            step("second", FlowRow::End)?,
        ],
        arguments: vec![ArgumentRow {
            step: reader.to_owned(),
            name: ParamName::parse("x").map_err(|why| format!("{why:?}"))?,
            source: SourceRow::Context(
                ContextRef::parse(reference).map_err(|why| format!("{why:?}"))?,
            ),
        }],
        branches: 0,
        unread: Vec::new(),
    })
}

/// A reference to the step itself, a later step or an unknown step is refused when the plan is read; a reference to an earlier step reads.
pub fn forward_refused() -> Verdict {
    let earlier = match plan_rows("second", ".step.first.id").map(|rows| plan_from_rows(&rows)) {
        Ok(read) => read,
        Err(why) => return red(why),
    };
    if earlier.is_err() {
        return red("a reference to an earlier step was refused".to_owned());
    }
    for (reader, reference) in [
        ("first", ".step.first.id"),
        ("first", ".step.second.id"),
        ("second", ".step.second.id"),
        ("second", ".step.nowhere.id"),
    ] {
        let rows = match plan_rows(reader, reference) {
            Ok(rows) => rows,
            Err(why) => return red(why),
        };
        match plan_from_rows(&rows) {
            Err(ReadRefused::ForwardReference { .. }) => {}
            other => {
                return red(format!(
                    "{reader} reading {reference} was not refused with forward-reference: {:?}",
                    other.map(|_| ())
                ));
            }
        }
    }
    green(
        "a reference to the step itself, a later step or an unknown step is refused with forward-reference when the plan is read; an earlier step reads",
    )
}

/// The mode, the target and the word are typed names or keys: a reference text is none of them, so a step cannot carry one.
pub fn only_in_value() -> Verdict {
    for text in [".input.x", ".subject", ".step.a.b"] {
        if ModuleName::parse(text).is_ok() || CommandWord::parse(text).is_ok() {
            return red(format!(
                "a module or a word accepted the reference `{text}`"
            ));
        }
    }
    let mut rows = match plan_rows("second", ".step.first.id") {
        Ok(rows) => rows,
        Err(why) => return red(why),
    };
    rows.steps[0].task = ".input.x".to_owned();
    match plan_from_rows(&rows) {
        Err(ReadRefused::NotRunnable { .. }) => green(
            "a step whose module, word or task is written as a reference is refused when the plan is read (the module and the word cannot hold one, the task key is refused as not runnable)",
        ),
        other => red(format!(
            "a task written as a reference was not refused: {:?}",
            other.map(|_| ())
        )),
    }
}
