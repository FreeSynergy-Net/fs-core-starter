//! The text of the window description of the menu rows, and the variants of it: the menu fixture of the compositor (a `File` line with the
//! lines `Open` and `Delete`) and a `status-line` place bound to the views `status-text` and `status-problem`.
//!
//! Pattern: Fixture builder - one function turns a variant into the description text.

/// The blocks of the engine in full; the fallback variant lists the engine without the menu blocks.
pub const ALL_BLOCKS: [&str; 7] = [
    "app-window",
    "text",
    "status-line",
    "menu-bar",
    "menu-entry",
    "list",
    "item",
];

/// The same engine without `menu-bar` and `menu-entry`: the compositor falls back to `list` and `item`.
pub const FALLBACK_BLOCKS: [&str; 5] = ["app-window", "text", "status-line", "list", "item"];

/// What one window variant has.
#[derive(Clone, Copy)]
pub struct Variant {
    /// Does the description have the menu?
    pub menu: bool,
    /// Does the line `Delete` need a selected record (it is then disabled, nothing is selected)?
    pub delete_needs_selection: bool,
    /// Does the status line show a problem?
    pub problem: bool,
    /// The blocks the engine lists.
    pub blocks: &'static [&'static str],
}

impl Variant {
    /// The full window: menu, a disabled `Delete`, no problem, the engine with every block.
    pub const fn full() -> Self {
        Self {
            menu: true,
            delete_needs_selection: true,
            problem: false,
            blocks: &ALL_BLOCKS,
        }
    }
}

pub fn description(variant: Variant) -> String {
    let menu = if variant.menu {
        let on = if variant.delete_needs_selection {
            "on = \"selected\"\n"
        } else {
            ""
        };
        format!(
            r#"
[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.0.1, <0.2.0"
type = "Task"
scope = "all"

[[menu]]
elem = "menu:1"
kind = "menu"
label = "menu-file"

[[menu.entries]]
elem = "menu:1.0"
kind = "command"
label = "menu-open"
source = 1
command = "tasks.open"
key = "ctrl+o"

[[menu.entries]]
elem = "menu:1.1"
kind = "command"
label = "menu-delete"
source = 1
command = "tasks.delete"
{on}"#
        )
    } else {
        String::new()
    };
    format!(
        r#"
schema = 4
kind = "frontend"
id = "menu-window"
extends = "net.freesynergy.Tasks"
title = "menu-title"
{menu}
[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/note"
at = "note"
block = "text"
text = "menu-title"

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

[[message]]
elem = "message:title"
key = "menu-title"
lang = "en"
text = "Menu"

[[message]]
elem = "message:file"
key = "menu-file"
lang = "en"
text = "File"

[[message]]
elem = "message:open"
key = "menu-open"
lang = "en"
text = "Open"

[[message]]
elem = "message:delete"
key = "menu-delete"
lang = "en"
text = "Delete"
"#
    )
}
