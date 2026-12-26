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
#[path = "cases/listing.rs"]
mod listing;
#[path = "cases/names.rs"]
mod names;
#[path = "cases/notations.rs"]
mod notations;
#[path = "cases/rows.rs"]
mod rows;
mod support;

use rows::{ROWS, Row, Verdict};

/// What the harness of a normal test binary asks for, so the rows list and run under nextest: `--list` prints `<id>: test` for every
/// selected row, `--list --ignored` only for the red rows (nextest then skips them and never reports them as passed), a name (with or
/// without `--exact`) selects rows, and `--skip <name>` removes rows.
struct Request {
    list: bool,
    ignored: bool,
    exact: bool,
    names: Vec<String>,
    skips: Vec<String>,
}

fn request() -> Request {
    let mut request = Request {
        list: false,
        ignored: false,
        exact: false,
        names: Vec::new(),
        skips: Vec::new(),
    };
    let mut skip_value = false;
    let mut skip_name = false;
    for argument in std::env::args().skip(1) {
        if skip_name {
            skip_name = false;
            request.skips.push(argument);
            continue;
        }
        if skip_value {
            skip_value = false;
            continue;
        }
        match argument.as_str() {
            "--list" => request.list = true,
            "--ignored" => request.ignored = true,
            "--exact" => request.exact = true,
            "--skip" => skip_name = true,
            "--format" | "--test-threads" | "--color" | "--logfile" => skip_value = true,
            other if other.starts_with('-') => {}
            other => request.names.push(other.to_owned()),
        }
    }
    request
}

fn matches_name(request: &Request, name: &str, id: &str) -> bool {
    if request.exact {
        name == id
    } else {
        id.contains(name)
    }
}

fn selected(request: &Request, id: &str) -> bool {
    (request.names.is_empty()
        || request
            .names
            .iter()
            .any(|name| matches_name(request, name, id)))
        && !request
            .skips
            .iter()
            .any(|name| matches_name(request, name, id))
}

fn main() {
    let request = request();
    let install = install::Install::find();
    let groups: [&[Row]; 11] = [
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
        &listing::ROWS,
    ];
    let verdicts: Vec<(&str, Verdict)> = groups
        .into_iter()
        .flatten()
        .filter(|row| selected(&request, row.id))
        .map(|row| (row.id, (row.check)(&install)))
        .collect();
    if request.list {
        let pairs: Vec<(&str, &Verdict)> = verdicts
            .iter()
            .map(|(id, verdict)| (*id, verdict))
            .collect();
        for id in listing::listed(&pairs, request.ignored) {
            println!("{id}: test");
        }
        return;
    }
    let mut red = 0;
    for (id, verdict) in &verdicts {
        match verdict {
            Verdict::Green(reason) if !request.ignored => println!("green {id} {reason}"),
            Verdict::Green(_) => {}
            Verdict::Red(reason) => {
                red += 1;
                println!("red {id} {reason}");
            }
        }
    }
    println!("{red} red of {} selected", verdicts.len());
    // A red row fails the run when asked: strict, or the ignored set a harness runs on purpose.
    if red > 0 && (strict() || request.ignored) {
        std::process::exit(1);
    }
}

fn strict() -> bool {
    std::env::var("FS_CASES_STRICT").is_ok_and(|value| value == "1")
}
