# lua-foxgarden

Lua support for [FoxGarden](../foxgarden), as an extension rather than as part
of the editor.

It reaches the editor only through `fg-extension`, like
[`python-foxgarden`](../python-foxgarden). This checkout must sit beside
`foxgarden`, which compiles it in.

## What it contributes today

| Contribution | Detail |
|---|---|
| Language | `lua` (`.lua`), with `--` and `--[[ ]]` comments, and its file icon |
| Grammar | `tree-sitter-lua` with its own highlight query (`queries/highlights_lua.scm`), and the node kinds for sticky scroll and folding |
| Build tool | `lua`: runs a file with the first of `lua`, `lua5.5`, `lua5.4`, `luajit`, `lua5.3`, `lua5.2`, `lua5.1` on `PATH`, output unbuffered; the interpreter's error line (`lua: main.lua:3: ...`) is a clickable problem. A folder is a Lua project when it has `.luarc.json`, `.luarc.jsonc`, `.luacheckrc`, `.busted`, `stylua.toml`, `.stylua.toml`, `main.lua` or `init.lua` |
| Run marker | On a script's first statement. A module (a file with a top-level `return`) has none, and neither has a file defining `love.*` callbacks: LÖVE runs those |
| Language server | [`lua-language-server`](https://github.com/LuaLS/lua-language-server), installed by you and found on `PATH` (or at the path set in Settings ▸ Language Servers…) |

## Not here yet

Running tests with busted, and choosing the interpreter from `.luarc.json`'s
`runtime.version`.

## Development

```sh
cargo test --workspace
```
