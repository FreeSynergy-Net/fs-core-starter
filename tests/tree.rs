//! The frame rule of the starter: no drawing crate and no engine in its tree, and no `fs-kernel-*` or `fs-lib-*` crate named as a normal
//! dependency. The tree is read from `Cargo.lock`: the closure of the starter's own dependencies, without the ones its manifest lists as
//! dev-dependencies. The compositor lives in the window binary, never in the starter: no compositor crate is named, not even as a test tool.
//!
//! Pattern: Architecture test - reads the manifest and the lock, never builds anything.

use std::fs;
use std::path::Path;

#[path = "support/tree.rs"]
mod support_tree;

use support_tree::{FORBIDDEN, lock_graph, normal_closure, read, table};

/// T-1: no drawing crate and no engine is in the tree of the starter.
#[test]
fn t1_no_drawing_crate_and_no_engine_in_the_tree() {
    let closure = normal_closure();
    assert!(closure.len() > 10, "the lock was not read: {closure:?}");
    let found: Vec<&String> = closure
        .iter()
        .filter(|name| FORBIDDEN.iter().any(|word| name.contains(word)))
        .collect();
    assert!(
        found.is_empty(),
        "drawing or engine crates in the tree: {found:?}"
    );
}

/// T-2: no compositor crate is named by the manifest, as a dependency or as a dev-dependency (the compositor lives in the window binary).
#[test]
fn t2_no_compositor_crate_is_named() {
    let manifest = read("Cargo.toml");
    for section in ["[dependencies]", "[dev-dependencies]"] {
        let named = table(&manifest, section);
        assert!(
            named.iter().all(|name| !name.contains("compositor")),
            "a compositor crate in {section}: {named:?}"
        );
    }
    assert!(
        !normal_closure()
            .iter()
            .any(|name| name.contains("compositor"))
    );
}

/// T-3: neither the manifest (also the dev-dependencies) nor the lock names an `fs-kernel-*`, `fs-lib-*` or `fs-core-types` crate.
#[test]
fn t3_no_kernel_or_lib_crate_is_a_normal_dependency() {
    let manifest = read("Cargo.toml");
    let named = |name: &String| name.starts_with("fs-kernel-") || name.starts_with("fs-lib-");
    assert!(
        table(&manifest, "[dependencies]")
            .iter()
            .all(|name| !named(name))
    );
    assert!(
        table(&manifest, "[dev-dependencies]")
            .iter()
            .all(|name| !named(name))
    );
    let lock = lock_graph(&read("Cargo.lock"));
    assert!(
        !lock.contains_key("fs-core-types"),
        "fs-core-types is in the graph"
    );
    assert!(
        lock.keys().all(|name| !named(name)),
        "an old kernel or lib crate is in the graph"
    );
}

fn code_of(folder: &Path, out: &mut String) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            code_of(&path, out);
        } else {
            out.push_str(&fs::read_to_string(&path).unwrap());
        }
    }
}

/// T-4: the code of the starter names no kernel or lib crate.
#[test]
fn t4_the_code_names_no_kernel_or_lib_crate() {
    let mut text = String::new();
    code_of(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut text,
    );
    for needle in ["fs_kernel_", "fs_lib_"] {
        assert!(!text.contains(needle), "the code names {needle}");
    }
}
