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
        operator: None,
        seat: None,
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
        cases: Vec::new(),
        tests: Vec::new(),
        members: 0,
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
    ".input.x".clone_into(&mut rows.steps[0].task);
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

/// `.subject` is the one root without a field path: `.subject.<anything>` is refused, never read. (Resolving `.subject` to the object id text is the
/// run's job and stays its own row.)
pub fn subject_text() -> Verdict {
    match ContextRef::parse(".subject") {
        Ok(ContextRef::Subject) => {}
        other => return red(format!("`.subject` was not read as the subject: {other:?}")),
    }
    for text in [".subject.title", ".subject.a.b", ".subject."] {
        if let Ok(read) = ContextRef::parse(text) {
            return red(format!("`{text}` was read as {read:?}, not refused"));
        }
    }
    green(
        "`.subject` is the subject without a field path, `.subject.<field>` is refused by the value, never read",
    )
}

/// The golden vectors: text and canonical bytes of the three kinds (the same bytes as the value crate's own golden test, written here once more as
/// the starter's wire proof).
const GOLDEN: [(&str, &[u8]); 3] = [
    (".subject", &[0]),
    (".input.ab", &[1, 0, 0, 0, 2, b'a', b'b']),
    (
        ".step.s.x.yz",
        &[
            2, 0, 0, 0, 1, b's', 2, 0, 0, 0, 1, b'x', 0, 0, 0, 2, b'y', b'z',
        ],
    ),
];

/// Texts that are not the canonical spelling: each is refused, none is cleaned up into a reference.
const NOT_CANONICAL: [&str; 9] = [
    "",
    "subject",
    ".Subject",
    ".input.Title",
    " .input.title",
    ".input.title ",
    ".input.title.x",
    ".step.first",
    ".input.a_b",
];

/// `parse(text(r)) == r`, an accepted text is its own canonical form, and the bytes round trip with the golden vectors.
pub fn one_spelling() -> Verdict {
    for (text, golden) in GOLDEN {
        let Ok(reference) = ContextRef::parse(text) else {
            return red(format!("the golden text `{text}` was refused"));
        };
        if reference.text() != text
            || ContextRef::parse(&reference.text()).as_ref() != Ok(&reference)
        {
            return red(format!("`{text}` is not its own canonical form"));
        }
        if reference.to_bytes() != golden {
            return red(format!(
                "the bytes of `{text}` differ from the golden vector"
            ));
        }
        if ContextRef::from_bytes(golden).as_ref() != Ok(&reference) {
            return red(format!("the golden bytes of `{text}` did not read back"));
        }
    }
    for text in NOT_CANONICAL {
        if let Ok(read) = ContextRef::parse(text) {
            return red(format!("`{text}` was accepted as {read:?}"));
        }
    }
    green(
        "parse(text(r)) == r for the three kinds, an accepted text is its own canonical form, the golden bytes match and read back, nine non-canonical texts are refused",
    )
}
