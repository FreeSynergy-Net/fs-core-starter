//! The frame rule of the starter: no drawing crate and no engine in its tree, and no `fs-kernel-*` or `fs-lib-*` crate named as a normal
//! dependency. The tree is read from `Cargo.lock`: the closure of the starter's own dependencies, without the ones its manifest lists as
//! dev-dependencies (the fake compositor of the display kit is a test tool, never part of the program).
//!
//! Pattern: Architecture test - reads the manifest and the lock, never builds anything.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const FORBIDDEN: [&str; 7] = ["blinc", "bevy", "engine", "wgpu", "winit", "skia", "vello"];
const OWN: &str = "fs-core-starter";

fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap()
}

/// The package names of a manifest table such as `[dependencies]`.
fn table(manifest: &str, header: &str) -> Vec<String> {
    manifest
        .lines()
        .skip_while(|line| line.trim() != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim().to_owned()))
        .filter(|name| !name.starts_with('#') && !name.is_empty())
        .collect()
}

/// `name -> its dependency names` from the lock (a dependency line is `"name"` or `"name version (source)"`).
fn lock_graph(lock: &str) -> BTreeMap<String, Vec<String>> {
    let mut graph = BTreeMap::new();
    let mut current: Option<String> = None;
    let mut in_list = false;
    for line in lock.lines() {
        if let Some(name) = line.strip_prefix("name = ") {
            let name = name.trim_matches('"').to_owned();
            graph.entry(name.clone()).or_insert_with(Vec::new);
            current = Some(name);
        } else if line.starts_with("dependencies = [") {
            in_list = true;
        } else if in_list && line.trim() == "]" {
            in_list = false;
        } else if in_list {
            let entry = line.trim().trim_end_matches(',').trim_matches('"');
            let name = entry.split(' ').next().unwrap_or_default().to_owned();
            if let Some(list) = current.as_ref().and_then(|c| graph.get_mut(c)) {
                list.push(name);
            }
        }
    }
    graph
}

fn normal_closure() -> BTreeSet<String> {
    let dev: BTreeSet<String> = table(&read("Cargo.toml"), "[dev-dependencies]")
        .into_iter()
        .collect();
    let graph = lock_graph(&read("Cargo.lock"));
    let mut seen = BTreeSet::new();
    let mut todo: Vec<String> = graph[OWN]
        .iter()
        .filter(|name| !dev.contains(*name))
        .cloned()
        .collect();
    while let Some(name) = todo.pop() {
        if seen.insert(name.clone()) {
            todo.extend(graph.get(&name).cloned().unwrap_or_default());
        }
    }
    seen
}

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

/// T-2: the display kit and its engine contract are reached only through the dev-dependencies.
#[test]
fn t2_the_kit_is_a_test_tool_only() {
    let closure = normal_closure();
    assert!(!closure.contains("fs-core-compositor-kit"));
    assert!(!closure.contains("fs-core-engine-contract"));
    assert!(
        table(&read("Cargo.toml"), "[dev-dependencies]")
            .contains(&"fs-core-compositor-kit".to_owned())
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
    for old in ["fs-core-types"] {
        assert!(!lock.contains_key(old), "{old} is in the graph");
    }
    assert!(
        lock.keys().all(|name| !named(name)),
        "an old kernel or lib crate is in the graph"
    );
}

/// T-4: the code of the starter names no kernel or lib crate.
#[test]
fn t4_the_code_names_no_kernel_or_lib_crate() {
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("src")).unwrap() {
        let text = fs::read_to_string(entry.unwrap().path()).unwrap();
        for needle in ["fs_kernel_", "fs_lib_"] {
            assert!(!text.contains(needle), "the code names {needle}");
        }
    }
}
