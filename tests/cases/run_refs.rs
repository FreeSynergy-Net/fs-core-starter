//! The run-side rows of the context reference: a missing answer field, a secret and the subject, run through the real runner over the fakes.
//!
//! Pattern: Table of rows - one function per row.

use fs_core_command::{AnswerValue, CommandAnswer};
use fs_core_value::{BasicType, BasicValue as _, ObjectId};
use fs_workflow_runner::{FlowRow, RunState, StepOutcome};

use crate::runner::rows::{Verdict, green, red};
use crate::runner::run_fakes::{SUBJECT, reading, run, two_steps};

/// A missing answer field makes the run refuse with `unresolved-reference` naming step and field; nothing is sent for that step.
pub fn unresolved_refused() -> Verdict {
    let rows = match two_steps(".step.first.name") {
        Ok(rows) => rows,
        Err(why) => return red(why),
    };
    let object = match ObjectId::parse(SUBJECT) {
        Ok(id) => id,
        Err(why) => return red(format!("{why:?}")),
    };
    let (state, records, sent) = match run(&rows, CommandAnswer::Object(object), false) {
        Ok(ran) => ran,
        Err(why) => return red(why),
    };
    let second = records.get(1).map(|record| record.outcome.clone());
    let named = matches!(
        &second,
        Some(StepOutcome::Unresolved { code: "unresolved-reference", from: 1, field }) if field == "name"
    );
    if state == RunState::Refused && named && sent.len() == 1 {
        green(
            "a reference to a field the answer does not have stops the run with unresolved-reference naming step 1 and field `name`, and nothing is sent for the reading step",
        )
    } else {
        red(format!(
            "state {state:?}, second record {second:?}, {} commands sent",
            sent.len()
        ))
    }
}

/// An answer field that holds a Secret never becomes Command text: `secret-in-reference`, and the run record never holds the secret.
pub fn secret_refused() -> Verdict {
    let rows = match two_steps(".step.first.value") {
        Ok(rows) => rows,
        Err(why) => return red(why),
    };
    let secret = match AnswerValue::new(BasicType::Secret, "s3cr3t-text") {
        Ok(value) => value,
        Err(why) => return red(format!("{why:?}")),
    };
    let (state, records, sent) = match run(&rows, CommandAnswer::Output(secret), false) {
        Ok(ran) => ran,
        Err(why) => return red(why),
    };
    let kept = records.first().map(|record| record.outcome.clone());
    let refused = matches!(
        records.get(1).map(|record| &record.outcome),
        Some(StepOutcome::Unresolved {
            code: "secret-in-reference",
            ..
        })
    );
    let in_text = format!("{records:?}{sent:?}").contains("s3cr3t-text");
    if state == RunState::Refused
        && refused
        && kept == Some(StepOutcome::SecretWithheld)
        && sent.len() == 1
        && !in_text
    {
        green(
            "an answer field of kind secret is refused with secret-in-reference, never sent as text, and the run record holds SecretWithheld, not the secret",
        )
    } else {
        red(format!(
            "state {state:?}, first record {kept:?}, secret refused {refused}, secret in text {in_text}"
        ))
    }
}

/// `.subject` resolves to the object id text of the subject of the run.
pub fn subject_resolves() -> Verdict {
    let mut rows = match two_steps(".subject") {
        Ok(rows) => rows,
        Err(why) => return red(why),
    };
    rows.steps.truncate(1);
    rows.arguments = match reading("first", "target", ".subject") {
        Ok(argument) => vec![argument],
        Err(why) => return red(why),
    };
    rows.steps[0].flow = FlowRow::End;
    let object = match ObjectId::parse(SUBJECT) {
        Ok(id) => id,
        Err(why) => return red(format!("{why:?}")),
    };
    let (state, _, sent) = match run(&rows, CommandAnswer::Object(object), true) {
        Ok(ran) => ran,
        Err(why) => return red(why),
    };
    let expected = vec![vec![("target".to_owned(), SUBJECT.to_owned())]];
    if state == RunState::Done && sent == expected {
        green("`.subject` is sent as the canonical object id text of the subject of the run")
    } else {
        red(format!("state {state:?}, sent {sent:?}"))
    }
}
