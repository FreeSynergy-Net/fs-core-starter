//! The case runner: the four cases run from a dev install folder, one line per row: `green <id> <reason>` or
//! `red <id> <reason>`. A red row names the part that is not wired yet.
//!
//! The test has no harness (`harness = false`). By default it prints the table and exits 0, so the normal `cargo test` stays green while
//! rows are red; with the environment switch `FS_CASES_STRICT=1` the exit code is 1 while any row is red.
//!
//! The install folder comes from `--dev-install <folder>` (after `--` in `cargo test`) or the variable `FS_DEV_INSTALL`; without either a
//! minimal one is built under the target folder of the build.
//!
//! Pattern: Table of rows - the rows of the four cases are in `tests/cases/rows.rs`, the five groups (`inst-`, `clock-`, `rec-`, `more-`, `platform-`) in `tests/cases/groups_*.rs`, the install folder in `tests/cases/install.rs`.

#![cfg(unix)]

#[path = "cases/cfg_scan.rs"]
mod cfg_scan;
#[path = "cases/groups_clock.rs"]
mod groups_clock;
#[path = "cases/groups_decisions.rs"]
mod groups_decisions;
#[path = "cases/groups_files.rs"]
mod groups_files;
#[path = "cases/groups_install.rs"]
mod groups_install;
#[path = "cases/groups_more.rs"]
mod groups_more;
#[path = "cases/groups_platform.rs"]
mod groups_platform;
#[path = "cases/groups_platform_shape.rs"]
mod groups_platform_shape;
#[path = "cases/groups_record.rs"]
mod groups_record;
#[path = "cases/groups_surfaces.rs"]
mod groups_surfaces;
#[path = "cases/install.rs"]
mod install;
#[path = "cases/names.rs"]
mod names;
#[path = "cases/notations.rs"]
mod notations;
#[path = "cases/rows.rs"]
mod rows;
mod support;

use rows::{ROWS, Row, Verdict};

fn main() {
    let install = install::Install::find();
    let groups: [&[Row]; 10] = [
        &ROWS,
        &groups_install::ROWS,
        &groups_clock::ROWS,
        &groups_record::ROWS,
        &groups_more::ROWS,
        &groups_platform::ROWS,
        &groups_platform_shape::ROWS,
        &groups_surfaces::ROWS,
        &groups_files::ROWS,
        &groups_decisions::ROWS,
    ];
    let mut red = 0;
    let mut total = 0;
    for row in groups.into_iter().flatten() {
        total += 1;
        match (row.check)(&install) {
            Verdict::Green(reason) => println!("green {} {reason}", row.id),
            Verdict::Red(reason) => {
                red += 1;
                println!("red {} {reason}", row.id);
            }
        }
    }
    println!("{} green, {red} red", total - red);
    if red > 0 && std::env::var("FS_CASES_STRICT").is_ok_and(|value| value == "1") {
        std::process::exit(1);
    }
}
