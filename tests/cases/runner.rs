//! The runner of the case table (unix only; `tests/cases.rs` starts it).
#[path = "caps.rs"]
mod caps;
#[path = "cfg_scan.rs"]
mod cfg_scan;
#[path = "clock_window.rs"]
mod clock_window;
#[path = "compile_fail.rs"]
mod compile_fail;
#[path = "context_refs.rs"]
mod context_refs;
#[path = "decision_rows.rs"]
mod decision_rows;
#[path = "demo_rows.rs"]
mod demo_rows;
#[path = "demo_views.rs"]
mod demo_views;
#[path = "demo_window.rs"]
mod demo_window;
#[path = "demo_window_text.rs"]
mod demo_window_text;
#[path = "door.rs"]
mod door;
#[path = "files_host.rs"]
mod files_host;
#[path = "files_links.rs"]
mod files_links;
#[path = "files_rig.rs"]
mod files_rig;
#[path = "files_tree.rs"]
mod files_tree;
#[path = "files_tree_linux.rs"]
mod files_tree_linux;
#[path = "files_tree_rig.rs"]
mod files_tree_rig;
#[path = "groups_clock.rs"]
mod groups_clock;
#[path = "groups_decisions.rs"]
mod groups_decisions;
#[path = "groups_files.rs"]
mod groups_files;
#[path = "groups_install.rs"]
mod groups_install;
#[path = "groups_more.rs"]
mod groups_more;
#[path = "groups_platform.rs"]
mod groups_platform;
#[path = "groups_platform_shape.rs"]
mod groups_platform_shape;
#[path = "groups_record.rs"]
mod groups_record;
#[path = "groups_surfaces.rs"]
mod groups_surfaces;
#[path = "install.rs"]
mod install;
#[path = "language_rows.rs"]
mod language_rows;
#[path = "listing.rs"]
mod listing;
#[path = "lists.rs"]
mod lists;
#[path = "lists_mcp.rs"]
mod lists_mcp;
#[path = "menu_window.rs"]
mod menu_window;
#[path = "menu_window_text.rs"]
mod menu_window_text;
#[path = "names.rs"]
mod names;
#[path = "notations.rs"]
mod notations;
#[path = "outcome_rows.rs"]
mod outcome_rows;
#[path = "platform_os_rows.rs"]
mod platform_os_rows;
#[path = "platform_scan.rs"]
mod platform_scan;
#[path = "records_host.rs"]
mod records_host;
#[path = "rows.rs"]
mod rows;
#[path = "run_fakes.rs"]
mod run_fakes;
#[path = "run_refs.rs"]
mod run_refs;
#[path = "start_rows.rs"]
mod start_rows;
#[path = "../support/mod.rs"]
mod support;
#[path = "synonym_rows.rs"]
mod synonym_rows;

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

pub fn main() {
    platform_os_rows::probe_and_exit();
    let request = request();
    let install = install::Install::find();
    let groups: [&[Row]; 12] = [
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
        &demo_rows::ROWS,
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
