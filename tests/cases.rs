//! The case runner: the four cases of the core design run from a dev install folder, one line per row: `green <id> <reason>` or
//! `red <id> <reason>`. A red row names the part that is not wired yet.
//!
//! The test has no harness (`harness = false`). By default it prints the table and exits 0, so the normal `cargo test` stays green while
//! rows are red; with the environment switch `FS_CASES_STRICT=1` the exit code is 1 while any row is red.
//!
//! The install folder comes from `--dev-install <folder>` (after `--` in `cargo test`) or the variable `FS_DEV_INSTALL`; without either a
//! minimal one is built under the target folder of the build.
//!
//! Pattern: Table of rows - the rows are in `tests/cases/rows.rs`, the install folder in `tests/cases/install.rs`.

#![cfg(unix)]

#[path = "cases/install.rs"]
mod install;
#[path = "cases/names.rs"]
mod names;
#[path = "cases/notations.rs"]
mod notations;
#[path = "cases/rows.rs"]
mod rows;
mod support;

use rows::{ROWS, Verdict};

fn main() {
    let install = install::Install::find();
    let mut red = 0;
    for row in &ROWS {
        match (row.check)(&install) {
            Verdict::Green(reason) => println!("green {} {reason}", row.id),
            Verdict::Red(reason) => {
                red += 1;
                println!("red {} {reason}", row.id);
            }
        }
    }
    println!("{} green, {red} red", ROWS.len() - red);
    if red > 0 && std::env::var("FS_CASES_STRICT").is_ok_and(|value| value == "1") {
        std::process::exit(1);
    }
}
