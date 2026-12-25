//! The binary: reads the input, builds the module host over the install folder and runs the one request. In this head the door, the
//! compositor and the workflow host are not wired (see `fs_core_starter::unwired`): a syntax refusal, a program that is not installed and
//! a module that cannot start are real; everything behind a missing part is refused with a code.
//!
//! Pattern: Composition Root - the only place that chooses the real parts behind the ports.

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    use std::path::{Path, PathBuf};

    use fs_core_contract::command::CommandAnswer;
    use fs_core_format_command_line::answer_lines;
    use fs_core_module::installed::Installed;
    use fs_core_module::run::{Levels, Limits, ModuleHost, ProcessStarter};
    use fs_core_starter::unwired::{NoCompositor, NoDoor, NoNames, NoWorkflowHost};
    use fs_core_starter::{Exit, Parts, Request, Starter, Timing};

    let mut arguments = std::env::args_os();
    let called = arguments.next().unwrap_or_default();
    let arguments: Vec<String> = arguments
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let request = match Request::parse(&called, &arguments) {
        Ok(request) => request,
        Err(refusal) => {
            for line in answer_lines(&CommandAnswer::Refused(refusal)) {
                eprintln!("{line}");
            }
            return std::process::ExitCode::from(Exit::Usage.code());
        }
    };
    let install = request.install().map(Path::to_path_buf);
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let (Some(install), Some(runtime)) = (install, runtime) else {
        eprintln!("install-or-runtime-folder-missing");
        return std::process::ExitCode::from(Exit::Failed.code());
    };
    let Ok(installed) = Installed::open(&install, 0) else {
        eprintln!("install-folder-refused");
        return std::process::ExitCode::from(Exit::Failed.code());
    };
    let modules = ModuleHost::new(
        installed,
        Box::new(ProcessStarter::passing(["XDG_RUNTIME_DIR"])),
        &runtime,
        Limits::default(),
        Levels::default(),
    );
    let starter = Starter::new(Parts {
        modules,
        engine: &NoCompositor,
        acts: &NoWorkflowHost,
        stamps: &NoDoor,
        names: &NoNames,
        runtime: &runtime,
        timing: Timing::default(),
    });
    let outcome = starter.run(&request);
    for line in &outcome.lines {
        println!("{line}");
    }
    std::process::ExitCode::from(outcome.exit.code())
}

#[cfg(not(unix))]
fn main() {
    eprintln!("the starter runs on Unix systems only in this head");
}
