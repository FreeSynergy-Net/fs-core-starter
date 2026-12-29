//! The case runner: the four cases run from a dev install folder, one line per row: `green <id> <reason>` or
//! `red <id> <reason>`. A red row names the part that is not wired yet.
//!
//! The test has no harness (`harness = false`), but it answers the requests of a normal test binary (`--list`, a name, `--exact`, `--ignored`), so nextest lists and runs every row as one test. By default it prints the table and exits 0, so the normal `cargo test` stays green while
//! rows are red; with the environment switch `FS_CASES_STRICT=1` the exit code is 1 while any row is red.
//!
//! The install folder comes from `--dev-install <folder>` (after `--` in `cargo test`) or the variable `FS_DEV_INSTALL`; without either a
//! minimal one is built under the target folder of the build.
//!
//! Pattern: Table of rows - the rows of the four cases are in `tests/cases/rows.rs`, the five groups (`inst-`, `clock-`, `rec-`, `more-`, `platform-`) in `tests/cases/groups_*.rs`, the install folder in `tests/cases/install.rs`.

#[cfg(unix)]
#[path = "cases/runner.rs"]
mod runner;

#[cfg(unix)]
fn main() {
    runner::main();
}

/// The table runs from a dev install folder with unix sockets: on another system there is nothing to run.
#[cfg(not(unix))]
fn main() {}
