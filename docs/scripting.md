# Scripting

Boop-compatible JavaScript scripts.

## Metadata

```js
/** { "api":1, "name":"...", "description":"...", "author":"...", "icon":"", "tags":"a,b", "bias":0.5 } **/
```

## API

- `state.text` — selection if any, else full text
- `state.fullText` — full text
- `state.selection` — selected text (or empty)
- `state.insert(s)` — replace selection or insert at caret
- `state.postInfo(s)` — report info message
- `state.postError(s)` — report error message

## Runtime

- QuickJS via rquickjs
- 2s timeout (interrupt handler)
- 64 MiB memory limit
- No network/fs/shell/env/DOM access
- Scripts disabled until enabled in the UI

## Example

```js
/** { "api":1, "name":"Uppercase", "description":"Uppercase selection", "author":"me", "icon":"", "tags":"text", "bias":0.5 } **/
function main(state) {
  state.insert(state.text.toUpperCase());
}
```
