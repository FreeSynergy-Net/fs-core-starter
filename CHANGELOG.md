# Changelog

## Unreleased

1. Closing the window DETACHES: a window that ends with `Ok` no longer ends the program; the modules and their workflows keep running in the starter process and the instance socket stays. A later start of the same program opens a window again in the same process; `--quit` (`fs-<program> --quit`) ends the running program (`not-running` when none runs). A window that ends with a failure, a compositor refusal, or a start without an instance socket ends the program as before. Written with AI help (Claude Sonnet 5.5).

## 0.1.0

Working version, only lightly tested, may change.

1. The starter with input, act, render, the instance socket and exit codes.
