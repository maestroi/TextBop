# Compatibility

## Boop script compatibility

Supported:
- Metadata comment format (`/** { ... } **/`)
- `main(state)` top-level function
- `state.text`, `state.fullText`, `state.selection`, `state.insert()`, `state.postInfo()`, `state.postError()`
- Headless runtime with 2s timeout and 64 MiB memory budget

Not yet supported:
- Multiselect loops
- Modules
- `state.postInfo` with structured payloads

## CLI

- `textbop list` — list all actions
- `textbop describe <id>` — show action metadata
- `textbop run <id>` — stdin → stdout, exit codes: 0 ok, 1 error, 2 usage
- `textbop script <file>` — run a Boop-compatible script file against stdin
