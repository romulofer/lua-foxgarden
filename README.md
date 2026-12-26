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
| Build tool | `lua`: runs a file with the first of `lua`, `lua5.5`, `lua5.4`, `luajit`, `lua5.3`, `lua5.2`, `lua5.1` on `PATH`, or the one for the `runtime.version` of `.luarc.json`, output unbuffered; the interpreter's error line (`lua: main.lua:3: ...`) is a clickable problem. A folder is a Lua project when it has `.luarc.json`, `.luarc.jsonc`, `.luacheckrc`, `.busted`, `stylua.toml`, `.stylua.toml`, `main.lua`, `init.lua` or a `*.rockspec`; a script runs in any other project too. Running the project runs its `main.lua` |
| Run marker | On a script's first statement. A module (a file with a top-level `return`) has none, and neither has a file defining `love.*` callbacks: LÖVE runs those |
| Tests | A ▶ on each [busted](https://lunarmodules.github.io/busted/) block and test in a spec file (`*_spec*`, or under `spec`). busted is the project's own (`lua_modules/bin`), else the one on `PATH`, else `~/.luarocks/bin`'s. The run ends with a pass/fail summary, a failed test's row jumps to where it failed, and "Rerun Failed Tests" runs only those |
| Formatter | [StyLua](https://github.com/JohnnyMorganz/StyLua), for Format Document and Format on Save, where the project has a `stylua.toml` or `.stylua.toml` |
| Scripts | A file without an extension whose `#!` names Lua is Lua, and runs |
| Language server | [`lua-language-server`](https://github.com/LuaLS/lua-language-server), installed in Settings ▸ Language Servers… (its release for your platform, checked against a pinned checksum), or found on `PATH` or at the path set there |

## Development

```sh
cargo test --workspace
cargo test real_busted -- --ignored   # with busted on PATH
```
