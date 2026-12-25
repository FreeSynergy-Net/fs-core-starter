//! Case 4: the same bytes. `fs-core-starter tasks`, the call name `fs-tasks`, the text `fs:program/tasks` and the program file of tasks
//! give the same canonical command bytes; an explicit frontend or the other mode gives different bytes.
//!
//! Pattern: Conformance rows - the bytes are the contract's own canonical form, compared as they are.

#![cfg(unix)]

mod support;

use std::ffi::OsStr;

use fs_core_contract::command::encode;
use fs_core_format_program_file::parse;
use fs_core_starter::Request;
use support::{arguments, program_text};

fn bytes(called: &str, words: &[&str]) -> Vec<u8> {
    let request = Request::parse(OsStr::new(called), &arguments(words)).unwrap();
    encode(request.command()).unwrap()
}

/// E-1: four ways to say "show tasks" are one command.
#[test]
fn e1_four_notations_give_the_same_bytes() {
    let by_word = bytes("fs-core-starter", &["tasks"]);
    let by_name = bytes("/usr/bin/fs-tasks", &[]);
    let by_text = bytes("fs-core-starter", &["fs:program/tasks"]);
    let file = parse(&program_text("tasks", &["task"], &[("board", true)])).unwrap();
    let by_file = encode(&file.command()).unwrap();
    assert_eq!(by_word, by_text);
    assert_eq!(by_name, by_text);
    assert_eq!(by_file, by_text);
}

/// E-2: the install option is not part of the command.
#[test]
fn e2_the_install_folder_is_not_part_of_the_command() {
    assert_eq!(
        bytes("x", &["--dev-install", "/srv/install", "tasks"]),
        bytes("x", &["tasks"])
    );
}

/// E-3: an explicit frontend and the other mode are other commands.
#[test]
fn e3_another_frontend_or_mode_is_another_command() {
    let plain = bytes("x", &["tasks"]);
    assert_ne!(plain, bytes("x", &["fs:program/tasks?frontend=list"]));
    assert_ne!(plain, bytes("x", &["--act", "tasks"]));
}

/// E-4: the starter's own call name is no program.
#[test]
fn e4_the_starters_own_name_is_no_program() {
    assert!(Request::parse(OsStr::new("/usr/bin/fs-core-starter"), &[]).is_err());
}
