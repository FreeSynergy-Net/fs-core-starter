//! Cases 1 and 3: render a program in a window of the compositor, once per program.
//!
//! Pattern: Template Method - the same fixed steps for every program: the package, the single-instance place, the modules, the window,
//! the wait. The start frontend is resolved here, AFTER the command, from the program file (the format gives the program command only).

use std::ffi::OsStr;
use std::sync::Arc;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use fs_core_command::{FrontendName, Mode, Target};
use fs_core_compositor_contract::{
    ActorRef, EngineCode, EngineEvent, EngineRefusal, EventCursor, OpenWindow, WindowExit, WindowRef,
};
use fs_core_format_program_file::{Frontend, ProgramFile};
use fs_core_module::run::EnsureError;
use fs_core_value::ProgramName;

use crate::exit::{Exit, Outcome};
use crate::input::{QUIT, Request};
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

/// The words a later start handed over ask the running program to end.
fn is_a_quit(words: &[String]) -> bool {
    Request::parse(OsStr::new(""), words).is_ok_and(|request| request.quit())
}

/// How the wait for a window ended.
enum Waited {
    /// The window ended with this exit.
    Closed(WindowExit),
    /// A start asked the program to end.
    Quit,
    /// The compositor refused.
    Refused(Outcome),
}

/// What a program without a window waits for.
enum Next {
    /// A later start wants a window again.
    Reopen,
    /// The person quit the program.
    Quit,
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
        let mut words = vec![request.command().target_text()];
        if request.quit() {
            words.push(QUIT.to_owned());
        }
        let (own, running) = (program.clone(), frontend.name.clone());
        let check: Check = Arc::new(move |words| is_a_start_of(&own, &running, words));
        let serving = match claim(self.runtime, &program, &words, &check, self.timing.instance) {
            Claim::HandedOver(true) => return Outcome::done(),
            Claim::HandedOver(false) => {
                return Outcome::with_line(Exit::Failed, "instance-refused");
            }
            // a quit finds nobody to quit: nothing is started for it
            Claim::First(_) if request.quit() => {
                return Outcome::with_line(Exit::Failed, "not-running");
            }
            Claim::Unavailable(_) if request.quit() => {
                return Outcome::with_line(Exit::Failed, "instance-unavailable");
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
        let outcome = self.hold(&program, &frontend.name, window, serving.as_ref());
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

    /// The program lives until it is quit: a window closed with `Ok` DETACHES (the modules and their workflows keep running in this
    /// process, a later start of the same program opens a window again); a window that ends with a failure, a compositor refusal, or a
    /// program with no instance socket (nothing could ask it for a window again) ends it as before.
    fn hold(
        &self,
        program: &ProgramName,
        frontend: &FrontendName,
        first: WindowRef,
        serving: Option<&Serving>,
    ) -> Outcome {
        let mut window = first;
        loop {
            let exit = match self.wait(window, serving) {
                Waited::Quit => return Outcome::done(),
                Waited::Refused(outcome) => return outcome,
                Waited::Closed(exit) => exit,
            };
            let ended = Outcome {
                exit: Exit::of_window(exit),
                lines: Vec::new(),
            };
            let Some(serving) = serving else {
                return ended;
            };
            if ended.exit != Exit::Ok {
                return ended;
            }
            self.opened
                .lock()
                .expect("the list of opened programs is never poisoned")
                .retain(|name| name != program);
            match self.detached(serving) {
                Next::Quit => return Outcome::done(),
                Next::Reopen => {}
            }
            window = match self.open(program, frontend) {
                Ok(window) => window,
                Err(outcome) => return outcome,
            };
        }
    }

    /// Waits while no window is shown: a later start asks for a window again, or a quit ends the program.
    fn detached(&self, serving: &Serving) -> Next {
        loop {
            match serving
                .starts
                .recv_timeout(self.timing.poll.max(Duration::from_millis(1)))
            {
                Ok(words) if is_a_quit(&words) => return Next::Quit,
                Ok(_) => return Next::Reopen,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Next::Quit,
            }
        }
    }

    /// Waits until the window ends. A later start of the same program raises it; a quit ends the program.
    fn wait(&self, window: WindowRef, serving: Option<&Serving>) -> Waited {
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
                            return Waited::Closed(*exit);
                        }
                    }
                    cursor = batch.next;
                }
                Err(refusal) => return Waited::Refused(engine_outcome(&refusal)),
            }
            if let Some(serving) = serving {
                while let Ok(words) = serving.starts.try_recv() {
                    if is_a_quit(&words) {
                        return Waited::Quit;
                    }
                    let _ = self.engine.raise(window);
                }
            }
            std::thread::sleep(self.timing.poll.max(Duration::from_millis(1)));
        }
    }
}
