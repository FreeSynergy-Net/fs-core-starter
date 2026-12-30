# fs-core-starter

The starter of the new core. It takes ONE input, hands it to its format, finds the owner of the target, asks the module host to start what is needed, hands `Render` to the program's frontend or `Act` to the workflow host, and writes the output through the format. It knows no notation itself and holds no drawing crate, no engine and no compositor: the frontend binary (the window) attaches to the starter as a client.

1. Input: `fs-core-starter tasks`, the call name `fs-tasks`, or any `fs:` text (`fs-core-starter 'fs:tasks.new-task?title=x'`). The command-line format reads it; the starter only turns a bare program name into `fs:program/<name>`. `--dev-install <folder>` names the development install folder (never the working directory).
2. Act (case 2): the command goes to the workflow host through the port `ActPort`, with the stamp the door gave; the answer is written with `answer_lines`. No frontend is started.
3. Render (cases 1 and 3): the package folder `<install folder>/<program>` is opened once without following a link (owner is this user, not writable by others), `program.toml` is read (at most 64 KiB) and given to the program-file format, the start frontend is resolved from the file, the modules of the file are started through the module host, and the frontend of the program is started through the port `FrontendRun` (a process of its own that attaches to this host). A second start of the same program connects to `<runtime dir>/<program>.window.sock` (schema `instance.capnp`, one framed message each way, the runtime folder must be private) and ends; the frontend is raised. A start of another program starts a frontend of its own.
4. Exit codes: 0 ok, 1 failed, 2 syntax (`<format>-syntax`), 3 `word-unknown`, 4 forbidden (the door's code), 5 program not installed, 6 module cannot start, 7 window ended against the contract.

Ports (the real ones are other repos): `StampSource` (the door client of `fs-module-door`: carries stamps; the starter never mints), `ActPort` (the workflow host), `FrontendRun` (the start of the frontend binary). The binary wires none of them yet (`unwired`; a refusal `not-wired` exits 1): everything behind a missing part is refused with a code.

Left out on purpose: frontend choice, look, layouts, settings windows, MCP wiring, notices, first start, the update hook (the module host has it), sample data (a module does), the service log, packaging, `--check-system`, the version check of `requires` in the program file, rendering anything but a program, and handing a start of another program to a compositor in ANOTHER process.

This crate names no `fs-kernel-*` and no `fs-lib-*` crate as a dependency. 
