//! Cases 1 and 3: render a program through its frontend, once per program.
//!
//! Pattern: Template Method - the same fixed steps for every program: the package, the single-instance place, the modules, the frontend,
//! the wait. The start frontend is resolved here, AFTER the command, from the installer's record (the format gives the program command only).

use std::ffi::OsStr;
use std::sync::Arc;

use fs_core_command::{FrontendName, Mode, Target};
use fs_core_module::run::EnsureError;
use fs_core_os::PrivateFolder;
use fs_core_value::ProgramName;

use crate::exit::{Exit, Outcome};
use crate::frontend::{FrontendHandle, FrontendRefusal};
use crate::input::{QUIT, Request};
use crate::installed::{InstalledFrontend, InstalledProgram, ProgramRefusal};
use crate::instance::{Check, Claim, claim_in, open_runtime};
use crate::ports::AsMint;
use crate::starter::Starter;

/// The words a later start hands over are read as a request to show THIS frontend's program in the frontend it runs in (or in none named):
/// nothing else is taken. A start that asks for another frontend would only raise the frontend and lose its request, so it is refused.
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

pub(crate) fn frontend_outcome(refusal: FrontendRefusal) -> Outcome {
    Outcome::with_line(Exit::Failed, format!("frontend-refused: {}", refusal.0))
}

impl Starter<'_> {
    pub(crate) fn render(&self, request: &Request) -> Outcome {
        // the gate sits before the package, the instance claim and the module starts: the door names the person, or nothing happens (fail closed)
        if self.stamps.actor().is_none() {
            return Outcome::with_line(Exit::Forbidden, "no-actor");
        }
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
        let Some(frontend) = file.frontend(wanted) else {
            return Outcome::with_line(Exit::Usage, "frontend-unknown");
        };
        let mut words = vec![request.command().target_text()];
        if request.quit() {
            words.push(QUIT.to_owned());
        }
        let (own, running) = (program.clone(), frontend.name.clone());
        let check: Check = Arc::new(move |words| is_a_start_of(&own, &running, words));
        // the runtime folder is opened ONCE per start, judged on the handle: the claim and the frontend start use the same handle
        let folder = match open_runtime(self.node, self.runtime) {
            Ok(folder) => Arc::new(folder),
            Err(_) if request.quit() => {
                return Outcome::with_line(Exit::Failed, "instance-unavailable");
            }
            Err(cause) => return Outcome::with_line(Exit::Failed, cause.word()),
        };
        let serving = match claim_in(&folder, &program, &words, &check, self.timing.instance) {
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
        let running = match self.launch(&program, frontend, &folder) {
            Ok(running) => running,
            Err(outcome) => return outcome,
        };
        self.hold(&program, frontend, running, serving.as_ref())
    }

    fn package(&self, program: &ProgramName) -> Result<InstalledProgram, Outcome> {
        self.programs.program(program).map_err(|refusal| {
            if refusal == ProgramRefusal::NotInstalled {
                Outcome::with_line(
                    Exit::NotInstalled,
                    format!("program-not-installed: {program}"),
                )
            } else {
                Outcome::with_line(Exit::Failed, refusal.word())
            }
        })
    }

    fn modules_of(&self, file: &InstalledProgram) -> Result<(), Outcome> {
        let host = &self.modules;
        for need in &file.needs {
            let failed =
                |word: &str| Outcome::with_line(Exit::ModuleFailed, format!("{word}: {need}"));
            let name = need.clone();
            host.ensure_running(&name, &AsMint(self.stamps))
                .map_err(|error: EnsureError| failed(error.word()))?;
        }
        Ok(())
    }

    /// Starts the frontend of `program` (one process of its own; it attaches to this host as a client).
    pub(crate) fn launch(
        &self,
        program: &ProgramName,
        frontend: &InstalledFrontend,
        folder: &PrivateFolder,
    ) -> Result<Box<dyn FrontendHandle>, Outcome> {
        // the gate before any start: the door names the person, or nothing starts (fail closed)
        if self.stamps.actor().is_none() {
            return Err(Outcome::with_line(Exit::Forbidden, "no-actor"));
        }
        self.frontends
            .start(program, &frontend.name, frontend.engine.as_deref(), folder)
            .map_err(frontend_outcome)
    }
}
