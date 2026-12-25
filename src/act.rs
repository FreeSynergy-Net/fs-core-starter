//! Case 2: act without graphics.
//!
//! Pattern: Command - the command goes to the workflow host with the stamp of the person; the answer is written through the format.

use fs_core_contract::command::{CommandAnswer, DoorCode, Refusal, RefusalCode};
use fs_core_format_command_line::answer_lines;

use crate::exit::{Exit, Outcome};
use crate::input::Request;
use crate::starter::{Starter, refused};

impl Starter<'_> {
    pub(crate) fn act(&self, request: &Request) -> Outcome {
        let Some(stamp) = self.stamps.for_act() else {
            return refused(Refusal {
                code: RefusalCode::Door(DoorCode::parse("no-stamp").expect("a kebab door code")),
                detail: None,
            });
        };
        let answer = self.acts.act(request.command(), &stamp);
        let exit = match &answer {
            CommandAnswer::Refused(refusal) => Exit::of_refusal(&refusal.code),
            _ => Exit::Ok,
        };
        Outcome {
            exit,
            lines: answer_lines(&answer),
        }
    }
}
