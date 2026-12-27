//! The run-side rows of the context reference and the plan-check rows of the decision steps: they run the real runner of the workflow
//! module (`fs-workflow-runner`) over fake ports (a log, a wire, the declared words), the way the runner's own rows do.
//!
//! Pattern: Table of rows - one function per row; the fakes are at the end of the file.

use std::cell::RefCell;

use fs_core_command::{
    AnswerValue, Command, CommandAnswer, Param, ParamName, Target, WorkflowName,
};
use fs_core_value::{
    BasicType, BasicValue as _, CheckedName as _, CommandWord, ContextRef, KindName, ModuleName,
    ObjectId, Reference,
};
use fs_workflow_act::ActStart;
use fs_workflow_runner::{
    ArgumentRow, CaseRow, CommandDeclaration, CommandDeclarations, DecisionRefused, FlowRow, Link,
    LogRefused, Origin, OutcomeKind, PlanRows, RunHeader, RunLog, RunState, Runner, SourceRow,
    StepOutcome, StepRecord, StepRow, TestKind, TestRow, Wire, WireError, check_decisions,
    plan_from_rows,
};

use crate::runner::rows::{Verdict, green, red};

const SUBJECT: &str = "0193a5c0-7d3e-7000-8000-000000000001";

fn name<T, E: std::fmt::Debug>(made: Result<T, E>) -> Result<T, String> {
    made.map_err(|why| format!("{why:?}"))
}

fn call(id: &str, word: &str, flow: FlowRow) -> Result<StepRow, String> {
    Ok(StepRow {
        id: id.to_owned(),
        task: "call".to_owned(),
        module: Some(name(ModuleName::parse("tasks"))?),
        word: Some(name(CommandWord::parse(word))?),
        flow,
        operator: None,
        seat: None,
    })
}

fn reading(step: &str, parameter: &str, reference: &str) -> Result<ArgumentRow, String> {
    Ok(ArgumentRow {
        step: step.to_owned(),
        name: name(ParamName::parse(parameter))?,
        source: SourceRow::Context(name(ContextRef::parse(reference))?),
    })
}

/// `first` (word `make`) and `second` (word `link`, one argument `target` reading `reference`).
fn two_steps(reference: &str) -> Result<PlanRows, String> {
    Ok(PlanRows {
        name: name(WorkflowName::parse("object.create"))?,
        program: None,
        steps: vec![
            call("first", "make", FlowRow::Continue)?,
            call("second", "link", FlowRow::End)?,
        ],
        arguments: vec![reading("second", "target", reference)?],
        cases: Vec::new(),
        tests: Vec::new(),
        members: 0,
        unread: Vec::new(),
    })
}

fn start(subject: bool) -> Result<ActStart, String> {
    Ok(ActStart {
        workflow: name(WorkflowName::parse("object.create"))?,
        subject: if subject {
            Some(name(ObjectId::parse(SUBJECT))?)
        } else {
            None
        },
        inputs: Vec::new(),
    })
}

/// The state of a run, its step records and the parameters each step sent.
type RunOutcome = (RunState, Vec<StepRecord>, Vec<Vec<(String, String)>>);

/// Runs the plan of `rows` over the fakes; the first word answers `first_answer`.
fn run(rows: &PlanRows, first_answer: CommandAnswer, subject: bool) -> Result<RunOutcome, String> {
    let plan = name(plan_from_rows(rows))?;
    let world = World::new(first_answer);
    let runner = Runner::new(&world, &world, &world);
    let report = name(runner.run(&Seat, &plan, &start(subject)?))?;
    let records = world.records.borrow().clone();
    let sent = world.params.borrow().clone();
    Ok((report.state, records, sent))
}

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

// ---- the fake ports ----

struct Seat;

impl Origin for Seat {
    fn principal(&self) -> Reference {
        Reference::parse("person:a").expect("a reference")
    }
}

struct World {
    first_answer: CommandAnswer,
    records: RefCell<Vec<StepRecord>>,
    params: RefCell<Vec<Vec<(String, String)>>>,
}

impl World {
    fn new(first_answer: CommandAnswer) -> Self {
        Self {
            first_answer,
            records: RefCell::new(Vec::new()),
            params: RefCell::new(Vec::new()),
        }
    }
}

impl CommandDeclarations for &World {
    fn declaration(&self, _module: &ModuleName, word: &CommandWord) -> Option<CommandDeclaration> {
        Some(CommandDeclaration {
            word: word.clone(),
            kind: KindName::parse("Task").ok()?,
            activity: "Create".to_owned(),
            outcome: false,
        })
    }
}

impl RunLog for &World {
    fn begin(&self, _header: &RunHeader) -> Result<ObjectId, LogRefused> {
        ObjectId::parse("0193a5c0-7d3e-7000-8000-0000000000aa").map_err(|_| LogRefused("bad-id"))
    }

    fn step_done(
        &self,
        _run: &ObjectId,
        record: &StepRecord,
        _state: RunState,
    ) -> Result<(), LogRefused> {
        self.records.borrow_mut().push(record.clone());
        Ok(())
    }
}

struct Open<'a>(&'a World);

impl<'a> Wire<Seat> for &'a World {
    type Link = Open<'a>;

    fn connect(
        &self,
        _module: &ModuleName,
        _run: &Reference,
        _origin: &Seat,
    ) -> Result<Open<'a>, WireError> {
        Ok(Open(self))
    }
}

impl Link for Open<'_> {
    fn send(&self, command: &Command) -> Result<CommandAnswer, WireError> {
        let Target::Word { word, .. } = command.target() else {
            return Err(WireError("not-a-word"));
        };
        let texts = command
            .params()
            .iter()
            .filter_map(|(name, value)| match value {
                Param::Text(text) => Some((name.to_string(), text.clone())),
                Param::List(_) => None,
            })
            .collect();
        self.0.params.borrow_mut().push(texts);
        if word.as_str() == "make" {
            Ok(self.0.first_answer.clone())
        } else {
            ObjectId::parse(SUBJECT)
                .map(CommandAnswer::Object)
                .map_err(|_| WireError("bad-id"))
        }
    }
}
