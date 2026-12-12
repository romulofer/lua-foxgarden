use super::*;

#[test]
fn every_form_lua_language_server_reads_declares_the_version() {
    for text in [
        r#"{"runtime": {"version": "Lua 5.1"}}"#,
        r#"{"runtime.version": "Lua 5.1"}"#,
        r#"{"Lua.runtime.version": "Lua 5.1"}"#,
        r#"{"Lua": {"runtime": {"version": "Lua 5.1"}}}"#,
    ] {
        assert_eq!(version_in(text).as_deref(), Some("Lua 5.1"), "{text}");
    }
}

#[test]
fn comments_and_trailing_commas_are_read_as_the_server_reads_them() {
    let text = r#"{
        // the game targets LÖVE's LuaJIT
        "$schema": "https://raw.githubusercontent.com/LuaLS/vscode-lua/master/setting/schema.json",
        /* "runtime.version": "Lua 5.4", */
        "runtime.version": "LuaJIT",
        "diagnostics.globals": ["love",],
    }"#;
    assert_eq!(version_in(text).as_deref(), Some("LuaJIT"));
}

#[test]
fn a_file_without_a_version_or_that_does_not_parse_declares_none() {
    assert_eq!(version_in(r#"{"diagnostics.globals": ["vim"]}"#), None);
    assert_eq!(version_in(r#"{"runtime": {"version": 54}}"#), None);
    assert_eq!(version_in("{ not json"), None);
}

#[test]
fn a_version_names_its_dotted_then_undotted_interpreter() {
    assert_eq!(interpreters_for("Lua 5.4"), ["lua5.4", "lua54"]);
    assert_eq!(interpreters_for("LuaJIT"), ["luajit"]);
    assert_eq!(interpreters_for("luajit"), ["luajit"]);
    assert!(interpreters_for("Lua 5").is_empty());
    assert!(interpreters_for("Lua x.y").is_empty());
    assert!(interpreters_for("Luau").is_empty());
}

#[test]
fn the_json_file_is_read_before_the_jsonc_one() {
    let project = tempfile::tempdir().unwrap();
    assert_eq!(runtime_version(project.path()), None);
    std::fs::write(project.path().join(".luarc.jsonc"), r#"{"runtime.version": "Lua 5.3"}"#).unwrap();
    assert_eq!(runtime_version(project.path()).as_deref(), Some("Lua 5.3"));
    std::fs::write(project.path().join(".luarc.json"), r#"{"runtime.version": "Lua 5.2"}"#).unwrap();
    assert_eq!(runtime_version(project.path()).as_deref(), Some("Lua 5.2"));
}
