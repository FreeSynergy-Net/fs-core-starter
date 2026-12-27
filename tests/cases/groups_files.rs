//! Group `files-`: files and folders of a person. Every row is red and names the part that is not wired; no row is faked. The rows
//! follow the ruling on files and folders: a file is a stored object with one parent, a name is unique inside its parent under the
//! strictest comparison of a person's tree (Unicode normal form, then full case folding), a tree built on a linux disk keeps exact names,
//! a delete moves a whole subtree to the trash and a restore brings it back, a link may dangle, and a listing shows only what the asker
//! may see.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::runner::install::Install;
use crate::runner::rows::{Row, not_wired};

/// The rows of the group.
pub const ROWS: [Row; 7] = [
    Row {
        id: "files-create-in-root",
        check: |_: &Install| crate::runner::files_host::create_in_root(),
    },
    Row {
        id: "files-move-into-folder",
        check: |_: &Install| {
            not_wired(
                "object host: a file moves into a folder in one write that changes its one parent; a move of a folder into itself or below itself is refused",
            )
        },
    },
    Row {
        id: "files-name-collision-portable",
        check: |_: &Install| {
            not_wired(
                "object host: two names that differ only in case (after the Unicode normal form) in one folder of a person's tree are the same name, the second create is refused, two creates at once give one success and one refusal",
            )
        },
    },
    Row {
        id: "files-name-collision-linux",
        check: |_: &Install| {
            not_wired(
                "tree on a linux disk: case sensitivity is a fact of the format of the tree's root for the operating system family, not of a cfg branch and not of the OS part; the same two names differ by exact comparison and both exist; copying them into a person's tree is checked against the stricter rule",
            )
        },
    },
    Row {
        id: "files-delete-directory-to-trash",
        check: |_: &Install| {
            not_wired(
                "object host: deleting a directory moves the whole subtree to the trash as a state of the records, and a restore brings the subtree back to its parent; a name conflict on restore gives a new name or a question, never an overwrite",
            )
        },
    },
    Row {
        id: "files-link-dangling",
        check: |_: &Install| crate::runner::files_host::link_dangling(),
    },
    Row {
        id: "files-view-all-pictures-sees",
        check: |_: &Install| crate::runner::files_host::view_all_pictures(),
    },
];
