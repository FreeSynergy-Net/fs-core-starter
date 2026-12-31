//! The rig of the rows: an install folder with program packages and fake module services, a private runtime folder, the fake frontends
//! and the fakes of the ports, all in a temporary folder under the target folder of the build (never `/tmp`).
//!
//! Pattern: Test Fixture.

#![cfg(unix)]
#![allow(dead_code)]

pub mod fakes;
pub mod ports;
pub mod tree;

use std::fmt::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use fs_core_command::CommandAnswer;
use fs_core_module::run::{Levels, Limits, ModuleHost};
use fs_core_starter::{Clock, Parts, Starter, Timing, open_installed};

pub use fakes::Start;
use fakes::{FakeStarter, Seen};
use ports::{FakeActs, FakeDoor, FakeInstalled, Frontends};

pub struct World {
    pub dir: tempfile::TempDir,
    pub install: PathBuf,
    pub runtime: PathBuf,
    pub seen: Arc<Seen>,
    pub frontends: Frontends,
    pub acts: FakeActs,
    pub door: FakeDoor,
    pub installed: FakeInstalled,
    pub start: Start,
}

pub fn record() -> fs_core_value::ObjectId {
    fs_core_value::ObjectId::from_bytes([
        0x01, 0x93, 0xf5, 0xc2, 0, 0, 0x70, 0, 0x80, 0, 0, 0, 0, 0, 0, 1,
    ])
    .unwrap()
}

/// A clock that always says the same.
pub struct FixedClock(pub u64);

impl Clock for FixedClock {
    fn now_ms(&self) -> u64 {
        self.0
    }
}

pub fn name(text: &str) -> fs_core_value::ProgramName {
    use fs_core_value::CheckedName as _;
    fs_core_value::ProgramName::parse(text).unwrap()
}

pub fn private(path: &PathBuf) {
    std::fs::create_dir(path).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
}

/// A world whose act answers `answer` and whose module services start as `start` says.
pub fn world(start: Start, answer: CommandAnswer) -> World {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let install = dir.path().join("install");
    std::fs::create_dir(&install).unwrap();
    let runtime = dir.path().join("run");
    private(&runtime);
    let installed_at = install.clone();
    World {
        install,
        runtime,
        seen: Arc::new(Seen::default()),
        frontends: Frontends::default(),
        acts: FakeActs {
            seen: std::sync::Mutex::new(Vec::new()),
            answer,
        },
        door: FakeDoor {
            act_stamp: true,
            names_actor: true,
        },
        installed: FakeInstalled {
            install: installed_at,
            engine: std::sync::Mutex::new(None),
            refuse: std::sync::Mutex::new(None),
        },
        start,
        dir,
    }
}

/// The text of a program file: modules, and frontends with their `start` flag.
pub fn program_text(name: &str, modules: &[&str], frontends: &[(&str, bool)]) -> String {
    let mut text = format!(
        "format = \"fsp/1\"\nrole = \"program\"\n[program]\nname = \"{name}\"\nversion = \"0.1.0\"\ntitle = \"{name}-title\"\nicon = \"task-list\"\n"
    );
    for module in modules {
        let _ = write!(
            text,
            "[[module]]\nname = \"{module}\"\nrequires = \">=0.1.0, <0.2.0\"\n"
        );
    }
    for (frontend, start) in frontends {
        let _ = write!(
            text,
            "[[frontend]]\nname = \"{frontend}\"\ndescription = \"forms/{frontend}.toml\"\nstart = {start}\n"
        );
    }
    text
}

impl World {
    /// A module folder: `module.toml` and an executable `service`.
    pub fn module(&self, name: &str) {
        let home = self.install.join(name);
        std::fs::create_dir(&home).unwrap();
        std::fs::write(
            home.join("module.toml"),
            format!("name = \"{name}\"\nversion = \"0.1.0\"\n"),
        )
        .unwrap();
        std::fs::write(home.join("service"), "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(home.join("service"), std::fs::Permissions::from_mode(0o755))
            .unwrap();
    }

    /// A program package: a folder with `program.toml`.
    pub fn program(&self, name: &str, text: &str) {
        let home = self.install.join(name);
        std::fs::create_dir(&home).unwrap();
        std::fs::write(home.join("program.toml"), text).unwrap();
    }

    /// The usual program `tasks`: needs the module `task`, two frontends, the second one starts.
    pub fn tasks(&self) {
        self.module("task");
        self.program(
            "tasks",
            &program_text("tasks", &["task"], &[("list", false), ("board", true)]),
        );
    }

    /// A starter over the install folder as it is now.
    pub fn starter(&self) -> Starter<'_> {
        self.starter_over(&self.frontends)
    }

    /// The same starter over a frontend start of the caller (the real start, for the rows that look at the child).
    pub fn starter_over<'a>(
        &'a self,
        frontends: &'a dyn fs_core_starter::FrontendRun,
    ) -> Starter<'a> {
        let host = ModuleHost::new(
            fs_os_unix_peer::this_node(),
            open_installed(&self.install, &FixedClock(1234)).unwrap(),
            Box::new(FakeStarter {
                how: self.start,
                seen: Arc::clone(&self.seen),
            }),
            &self.runtime,
            Limits {
                cold_wait: Duration::from_secs(5),
                step_first: Duration::from_millis(5),
                step_longest: Duration::from_millis(20),
                call: Duration::from_secs(2),
                end_grace: Duration::from_millis(50),
                ..Limits::default()
            },
            Levels::default(),
        );
        Starter::new(Parts {
            node: fs_os_unix_peer::this_node(),
            modules: host,
            programs: &self.installed,
            frontends,
            acts: &self.acts,
            stamps: &self.door,
            runtime: &self.runtime,
            timing: Timing {
                poll: Duration::from_millis(5),
                instance: Duration::from_secs(2),
            },
        })
    }

    /// Waits until `count` frontends run, then returns them.
    pub fn windows(&self, count: usize) -> Vec<std::sync::Arc<ports::Run>> {
        let began = Instant::now();
        loop {
            let running = self.frontends.running();
            if running.len() >= count {
                return running;
            }
            assert!(
                began.elapsed() < Duration::from_secs(5),
                "no frontend started"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// Waits for `count` frontends and ends them all as a person closing the window does (they detach).
    pub fn close_all(&self, count: usize) {
        for run in self.windows(count) {
            *run.exit.lock().unwrap() = Some(fs_core_starter::FrontendExit::Ok);
        }
    }

    /// Asks the running program `program` to end (`--quit` handed over its instance socket); the answer is the hand-over.
    pub fn quit(&self, program: &str) {
        let request = fs_core_starter::Request::parse(
            std::ffi::OsStr::new("fs-core-starter"),
            &arguments(&[program, "--quit"]),
        )
        .unwrap();
        assert_eq!(
            self.starter().run(&request),
            fs_core_starter::Outcome::done()
        );
    }

    /// Closes `count` windows and quits the `programs` (a closed frontend only detaches: the program lives until it is quit).
    pub fn end(&self, count: usize, programs: &[&str]) {
        self.close_all(count);
        for program in programs {
            self.quit(program);
        }
    }

    pub fn window_count(&self) -> usize {
        self.frontends.running().len()
    }

    pub fn starts(&self) -> u32 {
        self.seen.starts.load(Ordering::SeqCst)
    }
}

pub fn arguments(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}
