//! Group `platform-` part two: the rows that guard the shape of the OS parts. The sealed rows are compile-fail rows (an outside crate
//! implementing a security part must not compile); the others name a rule of the node objects. All are red until the part is wired; no
//! row is faked.
//!
//! Pattern: Table of rows - one function per row, listed in `ROWS`.

use crate::runner::rows::{Row, Verdict, green, not_wired, red};

/// `random` is one concrete function: an outside crate can neither name a source nor hand one over, and two draws are two different
/// values. (Which callers draw through it is the connector's own row: its `accept` takes the connection id from `random` and refuses with
/// `NoRandom` where none exists.)
fn random_not_a_parameter(_: &crate::runner::install::Install) -> Verdict {
    let refused = crate::runner::compile_fail::fails_with(
        "E0405",
        &[
            "pub fn f(_: &dyn fs_core_os::RandomSource) {}\n",
            "pub struct Mine;\nimpl fs_core_os::RandomSource for Mine {}\n",
        ],
    );
    if matches!(refused, Verdict::Red(_)) {
        return refused;
    }
    let shape = crate::runner::compile_fail::fails_with(
        "E0308",
        &[
            "pub fn f(source: &mut dyn FnMut(&mut [u8])) { let _ = fs_core_os::random(source); }\n",
            "pub fn f(file: &mut std::fs::File) { let _ = fs_core_os::random(file); }\n",
        ],
    );
    if matches!(shape, Verdict::Red(_)) {
        return shape;
    }
    let (mut first, mut second) = ([0_u8; 32], [0_u8; 32]);
    if fs_core_os::random(&mut first).is_err() || fs_core_os::random(&mut second).is_err() {
        return red("the node of this build has no random source".to_owned());
    }
    if first == second || first == [0_u8; 32] {
        return red("two draws of `random` are equal or all zero".to_owned());
    }
    green(
        "`random` is a concrete function on a byte slice: no trait to implement, no source to hand over (compile-fail), and it draws",
    )
}

/// The two security parts a family answers but an outside crate must not: `privilege` and `boot_clock` are sealed (compile-fail), and
/// the fakes of the sealed parts are not nameable without the dev-only cfg (the compile half of the row; the architecture scan of the
/// public constructors of the door, the connector accept and the hosts is the other half).
fn sealed_privilege_and_boot_clock(_: &crate::runner::install::Install) -> Verdict {
    for part in ["PrivilegePart", "BootClockPart"] {
        let sealed = crate::runner::compile_fail::sealed(part);
        if matches!(sealed, Verdict::Red(_)) {
            return sealed;
        }
    }
    let kit = crate::runner::compile_fail::fails_with(
        "E0433",
        &[
            "pub fn f() { let _ = fs_core_os::fake::FakeNode::new; }\n",
            "pub fn f() { let _ = fs_core_os::kit::staged; }\n",
        ],
    );
    if matches!(kit, Verdict::Red(_)) {
        return kit;
    }
    let made = crate::runner::compile_fail::fails_with(
        "E0599",
        &[
            "pub fn f(path: &std::path::Path) { let _ = fs_core_os::TrustedTool::made_up_for_kit(path); }\n",
        ],
    );
    if matches!(made, Verdict::Red(_)) {
        return made;
    }
    green(
        "an outside crate cannot implement `privilege` or `boot_clock`, and the fakes and the kit are not nameable without the dev-only cfg",
    )
}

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
        check: random_not_a_parameter,
    },
    Row {
        id: "platform-away-is-refusal",
        check: |_| {
            not_wired(
                "for each security part an Away or reduced answer makes the caller refuse and never skip a check; an Away `boot_clock` never feeds a grace, deadline or epoch (nodes web, ios). The parts of the web and windows nodes answer Away (rows platform-peer-web, -windows, -privilege-web, -clock-boot-web); what is missing is the CALLER half: the connector `accept` is driven with a node whose parts are Away only through the dev-only seam `accept_with_node`, which exists under the test cfg `fs_core_os_fake` and so cannot be switched on from this runner (its rows are fs-core-connector tests/fake_rows)",
            )
        },
    },
    Row {
        id: "platform-distro-unknown",
        check: |_| {
            not_wired(
                "an unknown or unreadable os-release gives the linux node with `trusted_program` and `package_system` Away (node linux). The linux node does not read os-release yet: it answers the program and package parts without a distro, so the row stays red until the distro read (one handle-based read of the root-owned os-release inside fs-core-os, the places it may lie in are a decision for the security pair) is built",
            )
        },
    },
    Row {
        id: "platform-node-from-target-only",
        check: |_| {
            not_wired(
                "node and distro come only from the compile target and the root-owned os-release, never from environment, settings or flags (all nodes). `this_node()` takes no argument and is picked by cfg of the target (source of fs-core-os), but a runner row that proves the environment half needs the node name under a changed environment in a child process, and the distro half needs the distro read; neither is built here",
            )
        },
    },
    Row {
        id: "platform-harmony-not-linux",
        check: |_| {
            not_wired(
                "a harmony build (`*-linux-ohos`) gets no linux answer for any part (node harmony). `this_node()` has no harmony branch yet (an ohos target falls to the root node, every part Away); a harmony node and a target to build it for are not in this runner",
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
        check: sealed_privilege_and_boot_clock,
    },
    Row {
        id: "platform-unknown-distro-installs-nothing",
        check: |_| {
            not_wired(
                "with an unknown or unreadable os-release no package is installed, `package_system` is Away (node linux). Same blocker as platform-distro-unknown: the distro read is not built",
            )
        },
    },
];
