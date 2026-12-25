//! The dev install folder of the case runner: the folder given by `--dev-install <folder>` or `FS_DEV_INSTALL`, or a minimal one built in a
//! temporary folder under the target folder of the build (never `/tmp`).
//!
//! Layout: `<folder>/<module>/{module.toml, forms.toml, service}` and `<folder>/<program>/program.toml` (`fs-program/1`).
//!
//! Pattern: Test Fixture.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use crate::support::program_text;

/// The folder the rows read, and the temporary folder that keeps a built one alive.
pub struct Install {
    pub folder: PathBuf,
    pub _built: Option<tempfile::TempDir>,
}

impl Install {
    /// The folder named on the command line or in the environment, else a minimal built one.
    pub fn find() -> Self {
        let mut arguments = std::env::args().skip_while(|word| word != "--dev-install");
        let named = arguments
            .nth(1)
            .or_else(|| std::env::var("FS_DEV_INSTALL").ok());
        if let Some(folder) = named {
            return Self {
                folder: PathBuf::from(folder),
                _built: None,
            };
        }
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        build(dir.path());
        Self {
            folder: dir.path().to_owned(),
            _built: Some(dir),
        }
    }

    /// The text of the program file of `program`, or why it cannot be read.
    pub fn program_file(&self, program: &str) -> Result<String, String> {
        let path = self.folder.join(program).join("program.toml");
        std::fs::read_to_string(&path).map_err(|why| format!("{}: {why}", path.display()))
    }
}

fn module(folder: &Path, name: &str) {
    let home = folder.join(name);
    std::fs::create_dir(&home).unwrap();
    std::fs::write(
        home.join("module.toml"),
        format!("name = \"{name}\"\nversion = \"0.1.0\"\n"),
    )
    .unwrap();
    std::fs::write(home.join("forms.toml"), "").unwrap();
    std::fs::write(home.join("service"), "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(home.join("service"), std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn build(folder: &Path) {
    module(folder, "task");
    let home = folder.join("tasks");
    std::fs::create_dir(&home).unwrap();
    let text = program_text("tasks", &["task"], &[("list", false), ("board", true)]);
    std::fs::write(home.join("program.toml"), text).unwrap();
}
