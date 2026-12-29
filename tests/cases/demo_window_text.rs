//! The text of the tasks window and its SAMPLE DATA: the forms description of fs-tasks (`tasks/T1-task-list.toml`, a copy of fs-tasks
//! ab703a62 (the list is a table)) and the page of four sample tasks that the fake module link of the display kit serves. The tasks are NOT real data: no task
//! module is wired to the new compositor yet, and the window says so in its status line.
//!
//! Pattern: Fixture builder - constants for the description and the sample page, one list of the sample tasks for the sink.

use std::fmt::Write;

/// The blocks the description may name as places (and as frames).
pub const PLACE_BLOCKS: [&str; 8] = [
    "app-window",
    "workbench",
    "list",
    "table",
    "detail-page",
    "partial-notice",
    "empty-state",
    "checklist",
];

/// The blocks of the engine in full.
pub const ENGINE_BLOCKS: [&str; 13] = [
    "app-window",
    "workbench",
    "list",
    "item",
    "detail-page",
    "partial-notice",
    "empty-state",
    "checklist",
    "text",
    "status-line",
    "menu-bar",
    "menu-entry",
    "table",
];

/// The form the sample page answers (the form of the description's source).
pub const TASK_FORM: &str = "urn:fs:form:task";

/// The sample tasks: (record id, title, description, priority, start, due, duration, progress, percent, labels). SAMPLE DATA.
type Sample = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// The four sample tasks; one has no priority (a missing field is an empty value).
pub const SAMPLES: [Sample; 4] = [
    (
        "urn:uuid:0190a000-0000-7000-8000-00000000b001",
        "Write the report",
        "The quarterly report for the board",
        "2",
        "2026-12-28",
        "2026-12-31",
        "PT4H",
        "in-process",
        "60",
        "work, board",
    ),
    (
        "urn:uuid:0190a000-0000-7000-8000-00000000b002",
        "Buy bread",
        "",
        "",
        "2026-12-29",
        "2026-12-29",
        "PT15M",
        "needs-action",
        "0",
        "home",
    ),
    (
        "urn:uuid:0190a000-0000-7000-8000-00000000b003",
        "Call Ben",
        "About the invitation",
        "5",
        "2026-12-27",
        "2026-12-27",
        "PT10M",
        "completed",
        "100",
        "people",
    ),
    (
        "urn:uuid:0190a000-0000-7000-8000-00000000b004",
        "Water the plants",
        "",
        "7",
        "2026-12-30",
        "2027-01-02",
        "PT20M",
        "needs-action",
        "0",
        "home",
    ),
];

/// The (record id, title) pairs for the sink of the demo views.
pub const SAMPLE_TASKS: [(&str, &str); 4] = [
    (SAMPLES[0].0, SAMPLES[0].1),
    (SAMPLES[1].0, SAMPLES[1].1),
    (SAMPLES[2].0, SAMPLES[2].1),
    (SAMPLES[3].0, SAMPLES[3].1),
];

/// The status line before anything happens: it says plainly that the tasks are sample data.
pub const FIRST_STATUS: &str = "SAMPLE DATA: these four tasks are not real";

/// The page of the four sample tasks, in the record format of the compositor (a field with no value is left out).
#[must_use]
pub fn sample_page() -> String {
    let mut page = String::from("secret = []\n");
    for (id, title, description, priority, start, due, duration, progress, percent, labels) in
        SAMPLES
    {
        let _ = write!(page, "\n[[record]]\nid = \"{id}\"\ntitle = \"{title}\"\n");
        for (key, value) in [
            ("description", description),
            ("priority", priority),
            ("start", start),
            ("due", due),
            ("estimatedDuration", duration),
            ("progress", progress),
            ("percent", percent),
            ("labels", labels),
        ] {
            if !value.is_empty() {
                let _ = writeln!(page, "{key} = \"{value}\"");
            }
        }
    }
    page
}

/// The window description: the tasks page (list and detail) and the checklist page.
pub const DESCRIPTION: &str = include_str!("tasks/T1-task-list.toml");
