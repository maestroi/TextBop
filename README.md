# TextBop

A lightweight, privacy-first, cross-platform text transformation tool inspired by [Boop](https://github.com/IvanMathy/Boop).

Paste text, pick a transformation, get the result — locally, offline, no telemetry.

## Features

- **86 built-in transformations** across JSON, encoding, text, hashing, generators, time, structured data, DevOps (JWT, URL, k8s secrets, IPs, PEM/X.509, SSH keys) and blockchain (SOL/lamports, Solana pubkeys, Ethereum, conversions).
- **Boop-compatible scripting**: run JavaScript scripts with a sandboxed QuickJS runtime (2s timeout, 64 MiB memory budget, no network/fs/shell/env/DOM).
- **CLI**: `textbop list`, `textbop describe <id>`, `textbop run <id>`, `textbop script <file>` (stdin → stdout).
- **Desktop app**: Vue 3 + CodeMirror 6 + Tauri 2, fuzzy action palette (Ctrl/Cmd+B), renamable tabs (double-click or F2), selection transform, themes, settings persistence.
- **Privacy-first**: everything runs locally; no telemetry. Your text never leaves the machine. The only network activity is checking GitHub for app updates (desktop checks on launch; `textbop update` downloads verified releases).

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/maestroi/TextBop/main/install.sh | bash
```

Manual: download `textbop-linux-x86_64.tar.gz` from the latest release, extract `textbop` and `textbop-desktop`, and put them on your PATH.

## Quick start

```bash
# CLI
cargo run -p textbop-cli -- list
echo '{"b":2,"a":1}' | cargo run -p textbop-cli -- run json-format

# Desktop
cd apps/desktop && npm install && npm run build
cargo run -p textbop-desktop
```

## Architecture

```
apps/desktop/          Tauri 2 + Vue 3 desktop app
crates/textbop-core    Action trait, Registry (no Tauri/GUI deps)
crates/textbop-actions Built-in transformations (closure-backed)
crates/textbop-scripting  Boop-compatible QuickJS runtime
crates/textbop-cli     Clap CLI (stdin/stdout)
```

The core engine is independent of Tauri, the frontend, and the OS clipboard, so the CLI and desktop app share the same action registry.

## Scripting

Scripts are JavaScript with a metadata comment:

```js
/** { "api":1, "name":"My Script", "description":"...", "author":"me", "icon":"", "tags":"a,b", "bias":0.5 } **/
function main(state) {
  state.insert(state.text.toUpperCase());
}
```

`state.text` is the selection (or full text), `state.fullText` the full text, `state.selection` the selected text, `state.insert(s)` replaces the selection or inserts at the caret, `state.postInfo(s)` / `state.postError(s)` report messages. See [docs/scripting.md](docs/scripting.md).

## Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
cd apps/desktop && npm test && npm run typecheck
```

See [docs/development.md](docs/development.md) and [AGENTS.md](AGENTS.md).

## License

MIT — see [LICENSE](LICENSE).
