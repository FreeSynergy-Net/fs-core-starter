//! The text of the demo window and its SAMPLE DATA: one description (a menu `File` with `Open` and `Quit`, a task list, the clock text and a
//! status line) and the page of four sample tasks that the fake module link of the display kit serves. The tasks are NOT real data: no task
//! module is wired to the new compositor yet, and the window says so in its status line.
//!
//! Pattern: Fixture builder - constants for the description and the sample page, one list of the sample tasks for the sink.

use std::fmt::Write;

/// The blocks the description may name as places (the menu blocks are drawn by the engine, never named in a place).
pub const PLACE_BLOCKS: [&str; 4] = ["app-window", "text", "status-line", "list"];

/// The blocks of the engine in full.
pub const ENGINE_BLOCKS: [&str; 7] = [
    "app-window",
    "text",
    "status-line",
    "menu-bar",
    "menu-entry",
    "list",
    "item",
];

/// The form the sample page answers.
pub const TASK_FORM: &str = "urn:fs:form:task";

/// The sample tasks: (record id, title). SAMPLE DATA, served by `FakeModuleLink`.
pub const SAMPLE_TASKS: [(&str, &str); 4] = [
    ("urn:uuid:0190a000-0000-7000-8000-00000000b001", "Buy bread"),
    ("urn:uuid:0190a000-0000-7000-8000-00000000b002", "Call Ben"),
    (
        "urn:uuid:0190a000-0000-7000-8000-00000000b003",
        "Water the plants",
    ),
    (
        "urn:uuid:0190a000-0000-7000-8000-00000000b004",
        "Write the report",
    ),
];

/// The status line before anything happens: it says plainly that the tasks are sample data.
pub const FIRST_STATUS: &str = "SAMPLE DATA: these four tasks are not real";

/// The page of the four sample tasks, in the record format of the compositor.
pub fn sample_page() -> String {
    let mut page = String::from("secret = []\n");
    for (id, title) in SAMPLE_TASKS {
        let _ = write!(page, "\n[[record]]\nid = \"{id}\"\ntitle = \"{title}\"\n");
    }
    page
}

/// The window description: menu, task list, clock text, status line.
pub const DESCRIPTION: &str = r#"
schema = 4
kind = "frontend"
id = "demo-window"
extends = "net.freesynergy.Tasks"
title = "demo-title"

[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.0.1, <0.2.0"
type = "Task"
scope = "all"

[[menu]]
elem = "menu:1"
kind = "menu"
label = "demo-file"

[[menu.entries]]
elem = "menu:1.0"
kind = "command"
label = "demo-open"
source = 1
command = "tasks.open"
key = "ctrl+o"
on = "selected"

[[menu.entries]]
elem = "menu:1.1"
kind = "command"
label = "demo-quit"
source = 1
command = "app.quit"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/tasks"
at = "tasks"
block = "list"
source = 1
title = "demo-heading"

[[page.place.bind]]
elem = "bind:tasks/1"
slot = "label"
nth = 0
field = "title"
role = "display"

[[page.place]]
elem = "block:main/time"
at = "time"
block = "text"

[[page.place.bind]]
elem = "bind:time/1"
slot = "text"
nth = 0
view = "time-now"

[[page.place.bind]]
elem = "bind:time/2"
slot = "style"
nth = 0
view = "time-style"

[[page.place]]
elem = "block:main/status"
at = "status"
block = "status-line"

[[page.place.bind]]
elem = "bind:status/1"
slot = "text"
nth = 0
view = "status-text"

[[page.place.bind]]
elem = "bind:status/2"
slot = "problem"
nth = 0
view = "status-problem"

[[action]]
elem = "action:start"
at = "block:main/tasks"
trigger = "activate"
source = 1
command = "tasks.start"

[[message]]
elem = "message:title"
key = "demo-title"
lang = "en"
text = "Demo"

[[message]]
elem = "message:heading"
key = "demo-heading"
lang = "en"
text = "Sample tasks"

[[message]]
elem = "message:file"
key = "demo-file"
lang = "en"
text = "File"

[[message]]
elem = "message:open"
key = "demo-open"
lang = "en"
text = "Open"

[[message]]
elem = "message:quit"
key = "demo-quit"
lang = "en"
text = "Quit"
"#;
