//! Compile-fail rows: a source text is built by `rustc` against the very library the test was built with. It must fail for the named reason,
//! and a control source that uses the same library correctly must compile, so a failure of the environment cannot pass as a refusal.
//!
//! Pattern: Table of rows - one source and one expected error code per case.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::runner::install::scratch;
use crate::runner::rows::{Verdict, green, red};

/// The folders that hold the built libraries of the profile the test was built in: `deps`, and each `build/<package>/<hash>/out`
/// of a build that keeps its intermediate files apart.
fn library_folders(exe: &Path) -> Vec<PathBuf> {
    let Some(profile) = exe.ancestors().find(|folder| folder.join("build").is_dir()) else {
        return Vec::new();
    };
    let mut folders = vec![profile.join("deps")];
    let packages = std::fs::read_dir(profile.join("build"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok);
    for package in packages {
        let hashes = std::fs::read_dir(package.path())
            .into_iter()
            .flatten()
            .filter_map(Result::ok);
        folders.extend(hashes.map(|hash| hash.path().join("out")));
    }
    folders.retain(|folder| folder.is_dir());
    folders
}

/// The newest `lib<name>-*.rlib` in any of the folders.
fn library(folders: &[PathBuf], name: &str) -> Option<PathBuf> {
    let prefix = format!("lib{name}-");
    folders
        .iter()
        .filter_map(|folder| std::fs::read_dir(folder).ok())
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "rlib")
                && path
                    .file_name()
                    .and_then(|file| file.to_str())
                    .is_some_and(|file| file.starts_with(&prefix))
        })
        .max_by_key(|path| path.metadata().and_then(|meta| meta.modified()).ok())
}

/// What `rustc` said about one source: whether it built, and its words.
fn build(source: &str) -> Result<(bool, String), String> {
    let exe = std::env::current_exe().map_err(|why| why.to_string())?;
    let folders = library_folders(&exe);
    let library = library(&folders, "fs_core_os")
        .ok_or_else(|| format!("no built fs_core_os near {}", exe.display()))?;
    let folder = scratch();
    let file = folder.path().join("case.rs");
    std::fs::write(&file, source).map_err(|why| why.to_string())?;
    let output = Command::new("rustc")
        .args([
            "--edition",
            "2024",
            "--crate-type",
            "lib",
            "--emit=metadata",
            "--out-dir",
        ])
        .arg(folder.path())
        .args(
            folders
                .iter()
                .flat_map(|folder| ["-L".to_owned(), format!("dependency={}", folder.display())]),
        )
        .arg("--extern")
        .arg(format!("fs_core_os={}", library.display()))
        .arg(&file)
        .output()
        .map_err(|why| format!("rustc did not start: {why}"))?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    ))
}

/// The control source builds, and each given source fails with the error code.
pub fn fails_with(code: &str, sources: &[&str]) -> Verdict {
    match build("pub fn control() -> bool { fs_core_os::this_node().name().len() > 0 }") {
        Ok((true, _)) => {}
        Ok((false, words)) => return red(format!("the control source did not build: {words}")),
        Err(why) => return red(why),
    }
    for source in sources {
        match build(source) {
            Ok((false, words)) if words.contains(code) => {}
            Ok((false, words)) => return red(format!("failed, but not with {code}: {words}")),
            Ok((true, _)) => return red(format!("an outside crate built: {source}")),
            Err(why) => return red(why),
        }
    }
    green(&format!(
        "{} source(s) refused with {code}, the control source builds",
        sources.len()
    ))
}

/// An outside crate implementing the part (and so being a node of the family) does not compile: the trait is sealed.
pub fn sealed(part: &str) -> Verdict {
    fails_with(
        "E0277",
        &[&format!(
            "pub struct Mine;\nimpl fs_core_os::{part} for Mine {{}}\n"
        )],
    )
}
