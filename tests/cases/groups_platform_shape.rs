//! Group `platform-` part two: the rows that guard the shape of the OS parts. The sealed rows are compile-fail rows (an outside crate
//! implementing a security part must not compile); the others name a rule of the node objects. All are red until the part is wired; no
//! row is faked.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::runner::rows::{Row, Verdict, not_wired};

/// The rows of the group.
pub const ROWS: [Row; 15] = [
    Row {
        id: "platform-sealed-peer",
        check: |_| crate::runner::compile_fail::sealed("PeerPart"),
    },
    Row {
        id: "platform-sealed-trusted-path",
        check: |_| crate::runner::compile_fail::sealed("TrustedPathPart"),
    },
    Row {
        id: "platform-sealed-trusted-program",
        check: |_| crate::runner::compile_fail::sealed("TrustedProgramPart"),
    },
    Row {
        id: "platform-sealed-process-image",
        check: |_| crate::runner::compile_fail::sealed("ProcessImagePart"),
    },
    Row {
        id: "platform-sealed-key-file",
        check: |_| crate::runner::compile_fail::sealed("KeyFilePart"),
    },
    Row {
        id: "platform-sealed-private-folder",
        check: |_| crate::runner::compile_fail::sealed("PrivateFolderPart"),
    },
    Row {
        id: "platform-sealed-file-handle",
        check: |_| {
            let sealed = crate::runner::compile_fail::sealed("FileHandlePart");
            if matches!(sealed, Verdict::Red(_)) {
                return sealed;
            }
            crate::runner::compile_fail::fails_with(
                "E0308",
                &[
                    "pub fn f(part: &dyn fs_core_os::FileHandlePart, raw: &std::fs::File) { let _ = part.reopen_for_read(raw); }\n",
                ],
            )
        },
    },
    Row {
        id: "platform-random-not-a-parameter",
        check: |_| {
            not_wired(
                "random is a concrete function or type inside fs-core-os chosen by target, never an `Arc<dyn>` or a public trait; the connection id and the stamp nonce come from it; an outside crate cannot supply a source (compile-fail row, all nodes)",
            )
        },
    },
    Row {
        id: "platform-away-is-refusal",
        check: |_| {
            not_wired(
                "for each security part an Away or reduced answer makes the caller refuse and never skip a check; an Away `boot_clock` never feeds a grace, deadline or epoch (nodes web, ios)",
            )
        },
    },
    Row {
        id: "platform-distro-unknown",
        check: |_| {
            not_wired(
                "an unknown or unreadable os-release gives the linux node with `trusted_program` and `package_system` Away (node linux)",
            )
        },
    },
    Row {
        id: "platform-node-from-target-only",
        check: |_| {
            not_wired(
                "node and distro come only from the compile target and the root-owned os-release, never from environment, settings or flags (all nodes)",
            )
        },
    },
    Row {
        id: "platform-harmony-not-linux",
        check: |_| {
            not_wired(
                "a harmony build (`*-linux-ohos`) gets no linux answer for any part (node harmony)",
            )
        },
    },
    Row {
        id: "platform-peer-pid-source",
        check: |_| {
            not_wired(
                "`peer` names its pid source per node (linux SO_PEERCRED and procfs, apple LOCAL_PEERPID, FreeBSD cr_pid from 13, windows pipe client pid); no pid is Away for a door seat (all nodes)",
            )
        },
    },
    Row {
        id: "platform-sealed-privilege-and-boot-clock",
        check: |_| {
            not_wired(
                "an outside crate implementing `privilege` or `boot_clock` does not compile; no public constructor of the door, the connector accept or a host takes a sealed part (architecture row scanning the public API); fakes only behind the dev-only kit feature (all nodes)",
            )
        },
    },
    Row {
        id: "platform-unknown-distro-installs-nothing",
        check: |_| {
            not_wired(
                "with an unknown or unreadable os-release no package is installed, `package_system` is Away (node linux)",
            )
        },
    },
];
