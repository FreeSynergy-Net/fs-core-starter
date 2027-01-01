# Checklist

- [ ] 27.12. Surfaces rule (user MUST 27.12.): `Request::parse` (src/input.rs) still has its own syntax step before the command-line format: bare name to `fs:program/<name>` rewriting, `program_of` (call name `fs-<name>`), `--dev-install` splitting. Move the name rewriting and the call-name rule into `fs-core-format-command-line` (notation of a program); the starter keeps only the install-folder flag. Row in the case runner group "surfaces": the same command as command line, markdown link, `<fs-object>`, program file, workflow step and MCP call gives the SAME request byte for byte.

- [ ] WIP (C14, 01.01.2027): detach slice of the starter (input.rs, render.rs edits): unfinished, not compiled or tested; finish, run the gates, then ask ONE advisor for a row
