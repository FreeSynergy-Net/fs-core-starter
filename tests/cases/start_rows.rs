//! The generic start: any workflow, by name, from its rows over the starter and the runner (the ports are fakes, the starter and the runner are real).
//!
//! Pattern: Table of rows - one function per row.

use std::cell::RefCell;

use fs_core_command::{Command, CommandAnswer, Param, ParamName, Target, WorkflowName};
use fs_core_value::{
    BasicValue as _, CheckedName as _, CommandWord, ContextRef, KindName, ModuleName, ObjectId,
    Reference,
};
use fs_workflow_act::ActStart;
use fs_workflow_act_handler::Starter;
use fs_workflow_runner::{
    ArgumentRow, CommandDeclaration, CommandDeclarations, FlowRow, Link, LogRefused, Origin,
    PlanRows, RunHeader, RunLog, RunState, Runner, SourceRow, StepRecord, StepRow, Wire, WireError,
};
use fs_workflow_starter::{RowsUnreadable, RunStarter, WorkflowRows};

use crate::runner::rows::{Verdict, green, red};

const TASK: &str = "0193a5c0-7d3e-7000-8000-0000000000bb";
const RUN: &str = "0193a5c0-7d3e-7000-8000-0000000000aa";

fn new_task_rows() -> Result<PlanRows, String> {
    let bad = |why: String| why;
    Ok(PlanRows {
        name: WorkflowName::parse("new-task").map_err(|why| bad(format!("{why:?}")))?,
        program: None,
        steps: vec![StepRow {
            id: "create".to_owned(),
            task: "call".to_owned(),
            module: Some(ModuleName::parse("tasks").map_err(|why| bad(format!("{why:?}")))?),
            word: Some(CommandWord::parse("create").map_err(|why| bad(format!("{why:?}")))?),
            flow: FlowRow::End,
            operator: None,
            seat: None,
        }],
        arguments: vec![ArgumentRow {
            step: "create".to_owned(),
            name: ParamName::parse("title").map_err(|why| bad(format!("{why:?}")))?,
            source: SourceRow::Context(
                ContextRef::parse(".input.title").map_err(|why| bad(format!("{why:?}")))?,
            ),
        }],
        cases: Vec::new(),
        tests: Vec::new(),
        members: 0,
        unread: Vec::new(),
    })
}

struct Host(PlanRows);

impl WorkflowRows for Host {
    fn rows(&self, name: &WorkflowName) -> Result<Option<PlanRows>, RowsUnreadable> {
        Ok((name.as_str() == "new-task").then(|| self.0.clone()))
    }
}

struct Person;

impl Origin for Person {
    fn principal(&self) -> Reference {
        Reference::parse("person:a").unwrap_or_else(|_| unreachable!())
    }
}

/// A command sent: the word and its text parameters.
type Sent = (String, Vec<(String, String)>);

#[derive(Default)]
struct World {
    sent: RefCell<Vec<Sent>>,
    steps: RefCell<Vec<StepRecord>>,
    states: RefCell<Vec<RunState>>,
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
        ObjectId::parse(RUN).map_err(|_| LogRefused("bad-id"))
    }

    fn step_done(
        &self,
        _run: &ObjectId,
        record: &StepRecord,
        state: RunState,
    ) -> Result<(), LogRefused> {
        self.steps.borrow_mut().push(record.clone());
        self.states.borrow_mut().push(state);
        Ok(())
    }
}

struct Open<'a>(&'a World);

impl<'a> Wire<Person> for &'a World {
    type Link = Open<'a>;

    fn connect(
        &self,
        _module: &ModuleName,
        _run: &Reference,
        _origin: &Person,
    ) -> Result<Open<'a>, WireError> {
        Ok(Open(self))
    }
}

impl Link for Open<'_> {
    fn send(&self, command: &Command) -> Result<CommandAnswer, WireError> {
        let Target::Word { word, .. } = command.target() else {
            return Err(WireError("not-a-word"));
        };
        let params = command
            .params()
            .iter()
            .filter_map(|(name, value)| match value {
                Param::Text(text) => Some((name.to_string(), text.clone())),
                Param::List(_) => None,
            })
            .collect();
        self.0.sent.borrow_mut().push((word.to_string(), params));
        ObjectId::parse(TASK)
            .map(CommandAnswer::Object)
            .map_err(|_| WireError("bad-id"))
    }
}

/// "new task" started by name: the starter reads the rows, the runner calls `create` with the title from the input, the run ends done.
pub fn new_task() -> Verdict {
    let rows = match new_task_rows() {
        Ok(rows) => rows,
        Err(why) => return red(why),
    };
    let world = World::default();
    let starter = RunStarter::new(Host(rows), Runner::new(&world, &world, &world));
    let Ok(name) = WorkflowName::parse("new-task") else {
        return red("the workflow name did not parse".to_owned());
    };
    let start = ActStart {
        workflow: name,
        subject: None,
        inputs: match ParamName::parse("title") {
            Ok(title) => vec![(title, "Buy milk".to_owned())],
            Err(why) => return red(format!("{why:?}")),
        },
        via: None,
    };
    let run = match starter.start(&Person, &start) {
        Ok(run) => run,
        Err(why) => return red(format!("the start was refused: {why:?}")),
    };
    let sent = world.sent.borrow().clone();
    if run.to_string() != RUN
        || sent
            != [(
                "create".to_owned(),
                vec![("title".to_owned(), "Buy milk".to_owned())],
            )]
    {
        return red(format!("run {run}, sent {sent:?}"));
    }
    if world.states.borrow().last() != Some(&RunState::Done) {
        return red(format!(
            "the run ended in {:?}",
            world.states.borrow().last()
        ));
    }
    green(
        "the generic start runs `new-task` from its rows: one call `create` with the title from the input, the run record ends done (ports are fakes; the host and the Tasks module are not behind it yet)",
    )
}
