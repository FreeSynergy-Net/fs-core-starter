//! The life of a program after its first frontend: it DETACHES when the frontend ends with `Ok` (the modules and their workflows keep
//! running in the starter process), a later start starts a frontend again, and only a quit ends it.
//!
//! Pattern: State (shown / detached) - the loop over the two states of a running program, one place for the transitions.

use std::ffi::OsStr;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use fs_core_value::ProgramName;

use crate::exit::{Exit, Outcome};
use crate::frontend::{FrontendExit, FrontendHandle};
use crate::input::Request;
use crate::installed::InstalledFrontend;
use crate::instance::Serving;
use crate::starter::Starter;

/// The words a later start handed over ask the running program to end.
fn is_a_quit(words: &[String]) -> bool {
    Request::parse(OsStr::new(""), words).is_ok_and(|request| request.quit())
}

/// How the wait for a frontend ended.
enum Waited {
    /// The frontend ended with this exit.
    Ended(FrontendExit),
    /// A start asked the program to end.
    Quit,
}

/// What a program without a frontend waits for.
enum Next {
    /// A later start wants a frontend again.
    Reopen,
    /// The person quit the program.
    Quit,
}

impl Starter<'_> {
    /// The program lives until it is quit: a frontend that ends with `Ok` DETACHES (the modules and their workflows keep running in this
    /// process, a later start of the same program starts a frontend again); a frontend that ends with a failure, or a program with no
    /// instance socket (nothing could ask it for a frontend again) ends it as before.
    pub(crate) fn hold(
        &self,
        program: &ProgramName,
        frontend: &InstalledFrontend,
        first: Box<dyn FrontendHandle>,
        serving: Option<&Serving>,
    ) -> Outcome {
        let mut running = first;
        loop {
            let exit = match self.wait(running.as_mut(), serving) {
                Waited::Quit => return Outcome::done(),
                Waited::Ended(exit) => exit,
            };
            let ended = Outcome {
                exit: Exit::of_frontend(exit),
                lines: Vec::new(),
            };
            let Some(serving) = serving else {
                return ended;
            };
            if ended.exit != Exit::Ok {
                return ended;
            }
            match self.detached(serving) {
                Next::Quit => return Outcome::done(),
                Next::Reopen => {}
            }
            running = match self.launch(program, frontend, serving.folder()) {
                Ok(running) => running,
                Err(outcome) => return outcome,
            };
        }
    }

    /// Waits while no frontend runs: a later start asks for a frontend again, or a quit ends the program.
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

    /// Waits until the frontend ends. A later start of the same program raises it; a quit ends the program.
    fn wait(&self, running: &mut dyn FrontendHandle, serving: Option<&Serving>) -> Waited {
        loop {
            if let Some(exit) = running.exit() {
                return Waited::Ended(exit);
            }
            if let Some(serving) = serving {
                while let Ok(words) = serving.starts.try_recv() {
                    if is_a_quit(&words) {
                        // the frontend is asked to end first, never just dropped
                        running.stop();
                        return Waited::Quit;
                    }
                    running.raise();
                }
            }
            std::thread::sleep(self.timing.poll.max(Duration::from_millis(1)));
        }
    }
}
