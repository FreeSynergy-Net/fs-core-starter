//! The plan-check rows of the decision steps: only a declared operator steers a switch, and a switch over an outcome is total.
//!
//! Pattern: Table of rows - one function per row.

use fs_core_command::WorkflowName;
use fs_core_value::{CheckedName as _, CommandWord, KindName, ModuleName};
use fs_workflow_runner::{
    CaseRow, CommandDeclaration, CommandDeclarations, DecisionRefused, FlowRow, OutcomeKind,
    PlanRows, StepRow, TestKind, TestRow, check_decisions,
};

use crate::runner::rows::{Verdict, green, red};
use crate::runner::run_fakes::{call, name};

/// `ask` is a declared operator, every other word is ordinary.
struct Declared;

impl CommandDeclarations for Declared {
    fn declaration(&self, _module: &ModuleName, word: &CommandWord) -> Option<CommandDeclaration> {
        Some(CommandDeclaration {
            word: word.clone(),
            kind: KindName::parse("Task").ok()?,
            activity: "View".to_owned(),
            outcome: word.as_str() == "ask",
        })
    }
}

fn switch_rows(first_word: &str, kinds: &[OutcomeKind]) -> Result<PlanRows, String> {
    let mut cases = Vec::new();
    let mut tests = Vec::new();
    for (at, kind) in kinds.iter().enumerate() {
        let key = format!("case{at}");
        cases.push(CaseRow {
            step: "sw".to_owned(),
            key: key.clone(),
            flow: FlowRow::End,
        });
        tests.push(TestRow {
            case_key: key,
            of: "q".to_owned(),
            kind: TestKind::Answer(*kind),
        });
    }
    Ok(PlanRows {
        name: name(WorkflowName::parse("object.decide"))?,
        program: None,
        steps: vec![
            call("q", first_word, FlowRow::Continue)?,
            StepRow {
                id: "sw".to_owned(),
                task: "switch".to_owned(),
                module: None,
                word: None,
                flow: FlowRow::End,
                operator: None,
                seat: None,
            },
        ],
        arguments: Vec::new(),
        cases,
        tests,
        members: 0,
        unread: Vec::new(),
    })
}

/// A switch that tests an ordinary word is refused with `not-an-operator`; a declared operator steers.
pub fn only_declared_operators_steer() -> Verdict {
    let kinds = OutcomeKind::ALL;
    let (ordinary, declared) = match (switch_rows("make", &kinds), switch_rows("ask", &kinds)) {
        (Ok(ordinary), Ok(declared)) => (ordinary, declared),
        (Err(why), _) | (_, Err(why)) => return red(why),
    };
    match (
        check_decisions(&ordinary, &Declared),
        check_decisions(&declared, &Declared),
    ) {
        (Err(DecisionRefused::NotAnOperator { .. }), Ok(())) => green(
            "a switch over a word that does not declare an outcome is refused with not-an-operator when the plan is checked; over a declared operator it passes",
        ),
        other => red(format!("ordinary and declared gave {other:?}")),
    }
}

/// A switch over an outcome names each of the four kinds or has an `otherwise`; a missing kind is refused with `switch-incomplete`.
pub fn switch_is_total() -> Verdict {
    let three = [OutcomeKind::Yes, OutcomeKind::No, OutcomeKind::Nothing];
    let mut with_otherwise = match switch_rows("ask", &three) {
        Ok(rows) => rows,
        Err(why) => return red(why),
    };
    let incomplete = match switch_rows("ask", &three) {
        Ok(rows) => rows,
        Err(why) => return red(why),
    };
    with_otherwise.cases.push(CaseRow {
        step: "sw".to_owned(),
        key: "rest".to_owned(),
        flow: FlowRow::End,
    });
    match (
        check_decisions(&incomplete, &Declared),
        check_decisions(&with_otherwise, &Declared),
    ) {
        (Err(DecisionRefused::SwitchIncomplete { missing, .. }), Ok(()))
            if missing == [OutcomeKind::NotYet] =>
        {
            green(
                "a switch over an outcome that misses the kind not-yet is refused with switch-incomplete naming it when the plan is checked; an otherwise case makes it total",
            )
        }
        other => red(format!("incomplete and otherwise gave {other:?}")),
    }
}
