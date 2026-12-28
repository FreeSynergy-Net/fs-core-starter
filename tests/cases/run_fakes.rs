//! The fakes and builders of the run-side rows: rows of a plan, the start of a run, and the fake wire, log and declarations the real
//! runner of the workflow module runs over.
//!
//! Pattern: Test double (fakes behind the ports of the runner).

use std::cell::RefCell;

use fs_core_command::{Command, CommandAnswer, Param, ParamName, Target, WorkflowName};
use fs_core_value::{
    BasicValue as _, CheckedName as _, CommandWord, ContextRef, KindName, ModuleName, ObjectId,
    Reference,
};
use fs_workflow_act::ActStart;
use fs_workflow_runner::{
    ArgumentRow, CommandDeclaration, CommandDeclarations, FlowRow, Link, LogRefused, Origin,
    PlanRows, RunHeader, RunLog, RunState, Runner, SourceRow, StepRecord, StepRow, Wire, WireError,
    plan_from_rows,
};

pub const SUBJECT: &str = "0193a5c0-7d3e-7000-8000-000000000001";

pub fn name<T, E: std::fmt::Debug>(made: Result<T, E>) -> Result<T, String> {
    made.map_err(|why| format!("{why:?}"))
}

pub fn call(id: &str, word: &str, flow: FlowRow) -> Result<StepRow, String> {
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

pub fn reading(step: &str, parameter: &str, reference: &str) -> Result<ArgumentRow, String> {
    Ok(ArgumentRow {
        step: step.to_owned(),
        name: name(ParamName::parse(parameter))?,
        source: SourceRow::Context(name(ContextRef::parse(reference))?),
    })
}

/// `first` (word `make`) and `second` (word `link`, one argument `target` reading `reference`).
pub fn two_steps(reference: &str) -> Result<PlanRows, String> {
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

pub fn start(subject: bool) -> Result<ActStart, String> {
    Ok(ActStart {
        workflow: name(WorkflowName::parse("object.create"))?,
        subject: if subject {
            Some(name(ObjectId::parse(SUBJECT))?)
        } else {
            None
        },
        inputs: Vec::new(),
        via: None,
    })
}

/// The state of a run, its step records and the parameters each step sent.
pub type RunOutcome = (RunState, Vec<StepRecord>, Vec<Vec<(String, String)>>);

/// Runs the plan of `rows` over the fakes; the first word answers `first_answer`.
pub fn run(
    rows: &PlanRows,
    first_answer: CommandAnswer,
    subject: bool,
) -> Result<RunOutcome, String> {
    let plan = name(plan_from_rows(rows))?;
    let world = World::new(first_answer);
    let runner = Runner::new(&world, &world, &world);
    let report = name(runner.run(&Seat, &plan, &start(subject)?))?;
    let records = world.records.borrow().clone();
    let sent = world.params.borrow().clone();
    Ok((report.state, records, sent))
}

// ---- the fake ports ----

pub struct Seat;

impl Origin for Seat {
    fn principal(&self) -> Reference {
        Reference::parse("person:a").expect("a reference")
    }
}

pub struct World {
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

pub struct Open<'a>(&'a World);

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
