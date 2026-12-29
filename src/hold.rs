//! The life of a program after its first window: it DETACHES when the window is closed with `Ok` (the modules and their workflows keep
//! running in the starter process), a later start opens a window again, and only a quit ends it.
//!
//! Pattern: State (shown / detached) - the loop over the two states of a running program, one place for the transitions.

use std::ffi::OsStr;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use fs_compositor_contract::{EngineEvent, EventCursor, WindowExit, WindowRef};
use fs_core_command::FrontendName;
use fs_core_value::ProgramName;

use crate::exit::{Exit, Outcome};
use crate::input::Request;
use crate::instance::Serving;
use crate::render::engine_outcome;
use crate::starter::Starter;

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

impl Starter<'_> {
    /// The program lives until it is quit: a window closed with `Ok` DETACHES (the modules and their workflows keep running in this
    /// process, a later start of the same program opens a window again); a window that ends with a failure, a compositor refusal, or a
    /// program with no instance socket (nothing could ask it for a window again) ends it as before.
    pub(crate) fn hold(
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
                        // the window is closed through the engine first, never just dropped
                        let _ = self.engine.close(window);
                        return Waited::Quit;
                    }
                    let _ = self.engine.raise(window);
                }
            }
            std::thread::sleep(self.timing.poll.max(Duration::from_millis(1)));
        }
    }
}
