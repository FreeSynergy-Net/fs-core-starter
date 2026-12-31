//! The real start of a frontend: the window binary of the program is started as a process of its own, and it attaches to this host.
//!
//! Pattern: Adapter - the port [`FrontendRun`] over a child process. The rules of the start, each one a refusal with its own word:
//! the runtime folder is the OPENED private folder of the person (a relative path, a link or an open folder is refused, never a free path);
//! the binary is found by its name in OUR install folder and judged by the trusted-path part of the node (never `PATH`, never a name the
//! caller gives); the child gets a CLEARED environment plus only what a window needs, and no file handle beyond its standard streams;
//! no door and no module host stands in between (the attach itself is checked by peer user and stamp).
//! Known limit: the binary is judged by its path and started by its path, the window between the two is the trusted-path rule's.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use fs_core_command::FrontendName;
use fs_core_os::{OsNode, PathFloor, PathTarget, PrivateFolder};
use fs_core_value::ProgramName;
use rustix::process::{Pid, Signal, kill_process};

use crate::frontend::{FrontendExit, FrontendHandle, FrontendRefusal, FrontendRun};

/// The name of the window binary inside the install's binary folder.
pub const WINDOW_BINARY: &str = "fs-engine-blinc-window";

/// The environment names a window needs from the starter's own environment; nothing else is handed on.
const WINDOW_ENVIRONMENT: [&str; 2] = ["DISPLAY", "WAYLAND_DISPLAY"];

/// The one engine of today, by name.
pub const DEFAULT_ENGINE: &str = "blinc";

/// An engine NAME: one to 32 lower-case words of letters and digits, single dashes between them (no leading, trailing or double dash).
fn engine_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// Starts the window binary of the install folder.
pub struct SpawnFrontend {
    node: &'static dyn OsNode,
    binary_folder: PathBuf,
    runtime: PathBuf,
}

impl SpawnFrontend {
    /// A start over the node, the binary folder of OUR install (absolute; the binary is looked for by its name only below it) and the
    /// runtime path as the child's `XDG_RUNTIME_DIR` value (the starter's own; it is a NAME for the child, never a proof: the port hands
    /// over the OPENED folder, and the child opens and judges its own handle).
    #[must_use]
    pub fn new(node: &'static dyn OsNode, binary_folder: PathBuf, runtime: PathBuf) -> Self {
        Self {
            node,
            binary_folder,
            runtime,
        }
    }

    /// The environment of the child: nothing of the starter's, except what a window needs and the runtime folder.
    fn environment(runtime: &Path) -> Vec<(OsString, OsString)> {
        let mut named: Vec<(OsString, OsString)> = WINDOW_ENVIRONMENT
            .iter()
            .filter_map(|name| std::env::var_os(name).map(|value| ((*name).into(), value)))
            .collect();
        named.push(("XDG_RUNTIME_DIR".into(), runtime.as_os_str().to_owned()));
        named
    }
}

impl FrontendRun for SpawnFrontend {
    fn start(
        &self,
        program: &ProgramName,
        frontend: &FrontendName,
        engine: Option<&str>,
        // the proof that the runtime folder is private and ours: the starter opened it on the node; a start never trusts the path alone
        _folder: &PrivateFolder,
    ) -> Result<Box<dyn FrontendHandle>, FrontendRefusal> {
        if !self.runtime.is_absolute() || !self.binary_folder.is_absolute() {
            return Err(FrontendRefusal("path-not-absolute"));
        }
        // the engine is a NAME (the record's word, else the one engine of today): the binary is `fs-engine-<name>-window` by this one rule,
        // so a word from a package header can never pick another binary of the install (a module, a tool, the starter itself)
        let name = engine.unwrap_or(DEFAULT_ENGINE);
        if !engine_name(name) {
            return Err(FrontendRefusal("engine-name-refused"));
        }
        let binary = self.binary_folder.join(format!("fs-engine-{name}-window"));
        if self
            .node
            .trusted_path()
            .judge(&binary, &PathFloor::Person, PathTarget::File)
            .is_err()
        {
            return Err(FrontendRefusal("binary-untrusted"));
        }
        let child = Command::new(&binary)
            .env_clear()
            .envs(Self::environment(&self.runtime))
            .arg("--program")
            .arg(program.to_string())
            .arg("--frontend")
            .arg(frontend.as_str())
            .stdin(Stdio::null())
            .spawn()
            .map_err(|_| FrontendRefusal("frontend-not-started"))?;
        Ok(Box::new(Process { child }))
    }
}

/// The child process of a frontend.
struct Process {
    child: Child,
}

impl FrontendHandle for Process {
    fn exit(&mut self) -> Option<FrontendExit> {
        match self.child.try_wait() {
            Ok(None) => None,
            Ok(Some(status)) => Some(match status.code() {
                Some(0) => FrontendExit::Ok,
                Some(2) => FrontendExit::Usage,
                Some(7) => FrontendExit::Contract,
                _ => FrontendExit::Failed,
            }),
            Err(_) => Some(FrontendExit::Failed),
        }
    }

    /// Not wired: a later start of the running program needs a word of the attach contract that asks the frontend to show itself.
    fn raise(&mut self) {}

    fn stop(&mut self) {
        if let Some(pid) = self.running_pid() {
            let _ = kill_process(pid, Signal::TERM);
        }
    }
}

impl Process {
    /// The pid to signal, only while the child is NOT reaped: a reaped pid can be reused by another process, so nothing is sent after
    /// `try_wait` has seen the end.
    fn running_pid(&mut self) -> Option<Pid> {
        match self.child.try_wait() {
            Ok(None) => i32::try_from(self.child.id()).ok().and_then(Pid::from_raw),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M1: a stop after the child ended signals nothing (the pid may be reused); a running child is a target.
    #[test]
    fn stop_after_the_child_ended_signals_nothing() {
        let mut ended = Process {
            child: Command::new("true").spawn().expect("true"),
        };
        while ended.exit().is_none() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(ended.running_pid().is_none());
        ended.stop();
        let mut running = Process {
            child: Command::new("sleep").arg("30").spawn().expect("sleep"),
        };
        assert!(running.running_pid().is_some());
        running.stop();
        while running.exit().is_none() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}
