//! The reading of the starter's manifest and lock, shared by the architecture rows (`tests/tree.rs`) and the case runner (`tests/cases.rs`):
//! the closure of the starter's own dependencies in `Cargo.lock`, without the ones its manifest lists as dev-dependencies.
//!
//! Pattern: Test Fixture - reads the manifest and the lock, never builds anything.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const FORBIDDEN: [&str; 7] = ["blinc", "bevy", "engine", "wgpu", "winit", "skia", "vello"];
const OWN: &str = "fs-core-starter";

pub fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap()
}

/// The package names of a manifest table such as `[dependencies]`.
pub fn table(manifest: &str, header: &str) -> Vec<String> {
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
pub fn lock_graph(lock: &str) -> BTreeMap<String, Vec<String>> {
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

pub fn normal_closure() -> BTreeSet<String> {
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
