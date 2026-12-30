# Changelog

## Unreleased

1. The starter is the window-less program host: `Render` starts the frontend of the program through the port `FrontendRun` (a frontend binary that attaches to the starter as a client) and the starter holds no compositor, no engine and no `Names` port; the attach host (`ProgramAttachHost`) answers what a frontend asks. A frontend that ends with `Ok` DETACHES: a window that ends with `Ok` no longer ends the program; the modules and their workflows keep running in the starter process and the instance socket stays. A later start of the same program starts a frontend again in the same process; `--quit` (`fs-<program> --quit`) ends the running program (`not-running` when none runs). A frontend that ends with a failure, a refused start, or a start without an instance socket ends the program as before. Written with AI help (Claude Sonnet 5.5).

## 0.1.0

Working version, only lightly tested, may change.

1. The starter with input, act, render, the instance socket and exit codes.
