//! Group `platform-` part two: the rows that guard the shape of the OS parts. The sealed rows are compile-fail rows (an outside crate
//! implementing a security part must not compile); the others name a rule of the node objects. All are red until the part is wired; no
//! row is faked.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::rows::{Row, not_wired};

/// The rows of the group.
pub const ROWS: [Row; 13] = [
    Row {
        id: "platform-sealed-peer",
        check: |_| {
            not_wired(
                "an outside crate implementing the `peer` part does not compile (compile-fail row, all nodes)",
            )
        },
    },
    Row {
        id: "platform-sealed-trusted-path",
        check: |_| {
            not_wired(
                "an outside crate implementing the `trusted_path` part does not compile (compile-fail row, all nodes)",
            )
        },
    },
    Row {
        id: "platform-sealed-trusted-program",
        check: |_| {
            not_wired(
                "an outside crate implementing the `trusted_program` part does not compile (compile-fail row, all nodes)",
            )
        },
    },
    Row {
        id: "platform-sealed-process-image",
        check: |_| {
            not_wired(
                "an outside crate implementing the `process_image` part does not compile (compile-fail row, all nodes)",
            )
        },
    },
    Row {
        id: "platform-sealed-key-file",
        check: |_| {
            not_wired(
                "an outside crate implementing the `key_file` part does not compile (compile-fail row, all nodes)",
            )
        },
    },
    Row {
        id: "platform-sealed-private-folder",
        check: |_| {
            not_wired(
                "an outside crate implementing the `private_folder` part does not compile (compile-fail row, all nodes)",
            )
        },
    },
    Row {
        id: "platform-sealed-file-handle",
        check: |_| {
            not_wired(
                "an outside crate implementing the `file_handle` part does not compile, and `reopen_for_read` takes only the judged handle type (compile-fail row, all nodes)",
            )
        },
    },
    Row {
        id: "platform-random-not-a-parameter",
        check: |_| {
            not_wired(
                "the public API of fs-core-connector and fs-core-door-* has no parameter, field or generic of a random type and no byte-source constructor; an outside crate cannot supply a source (all nodes)",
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
];
