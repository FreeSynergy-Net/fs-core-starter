//! Cases 1 and 3: render a program in a window of the compositor, once per program.
//!
//! Pattern: Template Method - the same fixed steps for every program: the package, the single-instance place, the modules, the window,
//! the wait. The start frontend is resolved here, AFTER the command, from the program file (the format gives the program command only).

use std::ffi::OsStr;
use std::sync::Arc;
use std::time::Duration;

use fs_core_command::{FrontendName, Mode, Target};
use fs_core_compositor_contract::{
    ActorRef, EngineCode, EngineEvent, EngineRefusal, EventCursor, OpenWindow, WindowRef,
};
use fs_core_format_program_file::{Frontend, ProgramFile};
use fs_core_module::run::EnsureError;
use fs_core_value::ProgramName;

use crate::exit::{Exit, Outcome};
use crate::input::Request;
use crate::instance::{Check, Claim, Serving, claim};
use crate::package::{PackageFault, open_root, read_program_file};
use crate::ports::AsMint;
use crate::starter::{Starter, refused};

/// The words a later start hands over are read as a request to show THIS window's program in the frontend it runs in (or in none named):
/// nothing else is taken. A start that asks for another frontend would only raise the window and lose its request, so it is refused.
fn is_a_start_of(program: &ProgramName, frontend: &FrontendName, words: &[String]) -> bool {
    Request::parse(OsStr::new(""), words).is_ok_and(|request| {
        let asked = match request.command().target() {
            Target::Program { frontend, .. } => frontend.as_ref(),
            _ => None,
        };
        request.command().mode() == Mode::Render
            && request.program().as_ref() == Some(program)
            && asked.is_none_or(|named| named == frontend)
    })
}

fn engine_outcome(refusal: &EngineRefusal) -> Outcome {
    let exit = match refusal.code() {
        EngineCode::DelegationRequired | EngineCode::ActorMismatch => Exit::Forbidden,
        _ => Exit::Failed,
    };
    Outcome::with_line(
        exit,
        format!("engine-refused: {}", refusal.clone().erase().name),
    )
}

fn start_frontend<'f>(
    file: &'f ProgramFile,
    wanted: Option<&FrontendName>,
) -> Option<&'f Frontend> {
    match wanted {
        Some(name) => file
            .frontends()
            .iter()
            .find(|frontend| frontend.name == *name),
        None => file.start_frontend(),
    }
}

impl Starter<'_> {
    pub(crate) fn render(&self, request: &Request) -> Outcome {
        let Some(program) = request.program() else {
            return Outcome::with_line(Exit::Usage, "render-target-unsupported");
        };
        let wanted = match request.command().target() {
            Target::Program { frontend, .. } => frontend.as_ref(),
            _ => None,
        };
        let file = match self.package(&program) {
            Ok(file) => file,
            Err(outcome) => return outcome,
        };
        let Some(frontend) = start_frontend(&file, wanted) else {
            return Outcome::with_line(Exit::Usage, "frontend-unknown");
        };
        let words = [request.command().target_text()];
        let (own, running) = (program.clone(), frontend.name.clone());
        let check: Check = Arc::new(move |words| is_a_start_of(&own, &running, words));
        let serving = match claim(self.runtime, &program, &words, &check, self.timing.instance) {
            Claim::HandedOver(true) => return Outcome::done(),
            Claim::HandedOver(false) => {
                return Outcome::with_line(Exit::Failed, "instance-refused");
            }
            Claim::First(serving) => Some(serving),
            Claim::Unavailable(_) => None,
        };
        if let Err(outcome) = self.modules_of(&file) {
            return outcome;
        }
        let window = match self.open(&program, &frontend.name) {
            Ok(window) => window,
            Err(outcome) => return outcome,
        };
        let outcome = self.wait(window, serving.as_ref());
        self.opened
            .lock()
            .expect("the list of opened programs is never poisoned")
            .retain(|name| *name != program);
        outcome
    }

    fn package(&self, program: &ProgramName) -> Result<ProgramFile, Outcome> {
        let root = self
            .root
            .get_or_init(|| open_root(self.modules.installed().root()));
        let read = match root {
            Ok(root) => read_program_file(root, program),
            Err(fault) => Err(fault.clone()),
        };
        read.map_err(|fault| match fault {
            PackageFault::NotInstalled => Outcome::with_line(
                Exit::NotInstalled,
                format!("program-not-installed: {program}"),
            ),
            PackageFault::Refused(word) => Outcome::with_line(Exit::Failed, word),
            PackageFault::Syntax(refusal) => refused(refusal),
        })
    }

    fn modules_of(&self, file: &ProgramFile) -> Result<(), Outcome> {
        let host = &self.modules;
        for need in file.modules() {
            let failed = |word: &str| {
                Outcome::with_line(Exit::ModuleFailed, format!("{word}: {}", need.name))
            };
            let name = need.name.clone();
            host.ensure_running(&name, &AsMint(self.stamps))
                .map_err(|error: EnsureError| failed(error.word()))?;
        }
        Ok(())
    }

    /// The first program opens a window of its own; a program started when the compositor already holds a window is opened as a target of
    /// the SAME compositor (never a second one).
    fn open(&self, program: &ProgramName, frontend: &FrontendName) -> Result<WindowRef, Outcome> {
        let mut opened = self
            .opened
            .lock()
            .expect("the list of opened programs is never poisoned");
        let unnamed = || Outcome::with_line(Exit::Failed, "frontend-unknown");
        let result = if opened.is_empty() {
            let actor: ActorRef = self
                .stamps
                .actor()
                .ok_or_else(|| Outcome::with_line(Exit::Forbidden, "no-actor"))?;
            let reference = self.names.frontend(program, frontend).ok_or_else(unnamed)?;
            self.engine.open(OpenWindow::new(reference, actor))
        } else {
            let target = self.names.target(program, frontend).ok_or_else(unnamed)?;
            self.engine.open_target(None, target)
        };
        let window = result.map_err(|refusal| engine_outcome(&refusal))?;
        opened.push(program.clone());
        Ok(window)
    }

    /// Waits until the window ends. A later start of the same program raises it; the exit is the exit of the window.
    fn wait(&self, window: WindowRef, serving: Option<&Serving>) -> Outcome {
        let mut cursor = EventCursor::first();
        loop {
            match self.engine.events(cursor) {
                Ok(batch) => {
                    for event in &batch.events {
                        if let EngineEvent::WindowClosed {
                            window: closed,
                            exit,
                            ..
                        } = event
                            && *closed == window
                        {
                            return Outcome {
                                exit: Exit::of_window(*exit),
                                lines: Vec::new(),
                            };
                        }
                    }
                    cursor = batch.next;
                }
                Err(refusal) => return engine_outcome(&refusal),
            }
            if let Some(serving) = serving {
                while serving.starts.try_recv().is_ok() {
                    let _ = self.engine.raise(window);
                }
            }
            std::thread::sleep(self.timing.poll.max(Duration::from_millis(1)));
        }
    }
}
