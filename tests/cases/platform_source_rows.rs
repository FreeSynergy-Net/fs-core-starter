//! The source-guard row of the connector's `accept`: the caller half of "away is a refusal".
//!
//! Pattern: Table of rows - one function per row; this one reads the source of the connector repo (the folders come from `FS_CASES_CORE_REPOS`)
//! and its workflows, so it needs no node of its own.

use crate::runner::install::Install;
use crate::runner::rows::{Verdict, green, not_wired, red};
use std::path::Path;

/// The caller half: the connector reads the node ONLY through `this_node()`, its dev seam exists only under the fake cfg, and a CI job builds
/// and runs the rows of that seam. The CI job is searched in the workflows of the connector repo; none = red.
pub fn away_is_refusal(_: &Install) -> Verdict {
    let Some(list) = std::env::var_os("FS_CASES_CORE_REPOS") else {
        return not_wired(
            "set FS_CASES_CORE_REPOS (the checkout folders of the core repos): the source guard reads the connector's accept",
        );
    };
    let Some(repo) = std::env::split_paths(&list).find(|repo| {
        repo.join("crates/fs-connection-local/src/accept.rs")
            .is_file()
    }) else {
        return not_wired("no listed repo holds crates/fs-connection-local/src/accept.rs");
    };
    let Ok(source) = std::fs::read_to_string(repo.join("crates/fs-connection-local/src/accept.rs"))
    else {
        return red("accept.rs cannot be read".to_owned());
    };
    let flat: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
    if !flat.contains("pub fn accept(link: &Link) -> Result<Accepted, AcceptRefused> { accept_on(fs_core_os::this_node(), link) }") {
        return red("the public `accept` is not exactly `accept_on(fs_core_os::this_node(), link)`: the node must come only from this_node()".to_owned());
    }
    let seam = "pub fn accept_with_node(";
    let Some(at) = flat.find(seam) else {
        return red("the dev seam `accept_with_node` is gone: the behavioural rows have no way to script a node".to_owned());
    };
    if !flat[..at].trim_end().ends_with("#[cfg(fs_core_os_fake)]") {
        return red("`accept_with_node` is reachable without `#[cfg(fs_core_os_fake)]`".to_owned());
    }
    if flat.matches("fs_core_os::this_node()").count() != 1 || flat.contains("pub fn accept_on") {
        return red("accept reads the node by another way than the one `this_node()` call, or `accept_on` is public".to_owned());
    }
    let ci = workflow_text(&repo);
    if !ci.contains("fs_core_os_fake") {
        return red("the source guard holds, but no CI job of the connector repo builds with `--cfg fs_core_os_fake` and runs its `fake_rows`: the behavioural proof (the rows of `accept_with_node` with Away parts) is never run in CI".to_owned());
    }
    green(
        "accept reads the node only through this_node(), the seam exists only under the fake cfg, and a CI job runs the fake rows",
    )
}

fn workflow_text(repo: &Path) -> String {
    let mut text = String::new();
    if let Ok(entries) = std::fs::read_dir(repo.join(".github/workflows")) {
        for entry in entries.flatten() {
            text.push_str(&std::fs::read_to_string(entry.path()).unwrap_or_default());
        }
    }
    text
}
