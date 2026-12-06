# lua-foxgarden

Lua support for [FoxGarden](../foxgarden), as an extension rather than as part
of the editor.

It reaches the editor only through `fg-extension`, like
[`python-foxgarden`](../python-foxgarden). This checkout must sit beside
`foxgarden`.

## What it contributes today

A scaffold so far:

| Contribution | Detail |
|---|---|
| Language | `lua` (`.lua`), with `--` and `--[[ ]]` comments, and its file icon |
| Grammar | `tree-sitter-lua` with its own highlight query (`queries/highlights_lua.scm`), and the node kinds for sticky scroll and folding |

## Not here yet

A build tool that runs a file with `lua`, run markers, the
[`lua-language-server`](https://github.com/LuaLS/lua-language-server), and
registration in `foxgarden`'s `crates/languages`.

## Development

```sh
cargo test --workspace
```
