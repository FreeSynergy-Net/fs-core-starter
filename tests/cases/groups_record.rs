//! Group `rec-`: a module with records. The module host's reading of its folder and its forms file run for real (the host's reader is a
//! dependency of the starter); create and list over the door are red rows that name the missing parts.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use fs_core_module::installed::Installed;
use fs_core_value::{CheckedName as _, ModuleName};

use crate::runner::install::{Install, module_with, scratch};
use crate::runner::rows::{Row, Verdict, green, not_wired, red};

const FORMS: &str = "[[form]]\nname = \"entry-edit\"\nversion = \"0.1.0\"\n";

/// The rows of the group.
pub const ROWS: [Row; 4] = [
    Row {
        id: "rec-create",
        check: |_| not_wired("object host serve + door: create a record"),
    },
    Row {
        id: "rec-list",
        check: |_| not_wired("object host serve + door: list the records"),
    },
    Row {
        id: "rec-module-read",
        check: module_read,
    },
    Row {
        id: "rec-form",
        check: form_declared,
    },
];

/// A dev install holding one records module, opened.
fn opened() -> (tempfile::TempDir, Result<Installed, String>) {
    let folder = scratch();
    module_with(folder.path(), "entry", FORMS);
    let opened = Installed::open(folder.path(), 0).map_err(|why| format!("{why:?}"));
    (folder, opened)
}

fn module_read(_: &Install) -> Verdict {
    let (_folder, opened) = opened();
    match opened {
        Ok(installed) if installed.list().count() == 1 && installed.skipped().is_empty() => {
            green("the module host reads the module folder: one module listed, none skipped")
        }
        Ok(installed) => red(format!(
            "listed {}, skipped {:?}",
            installed.list().count(),
            installed.skipped()
        )),
        Err(why) => red(format!("the module host refused the folder: {why}")),
    }
}

fn form_declared(_: &Install) -> Verdict {
    let (_folder, opened) = opened();
    let Ok(installed) = opened else {
        return red("the install folder was not opened".to_owned());
    };
    let name = ModuleName::parse("entry").unwrap();
    match installed.declared_forms(&name) {
        Ok(forms) if forms.len() == 1 && forms[0].name == "entry-edit" => {
            green("forms.toml of the module declares its form (name, version)")
        }
        Ok(forms) => red(format!("{} forms read, not the declared one", forms.len())),
        Err(why) => red(format!("forms refused: {why:?}")),
    }
}
