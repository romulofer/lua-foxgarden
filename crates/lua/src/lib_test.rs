use fg_extension::Registry;

use super::*;

const SAMPLE: &str = "local M = {}\n\nfunction M.greet(name)\n  return \"hi \" .. name\nend\n\nreturn M\n";

fn grammar() -> GrammarContribution {
    LuaExtension.contributions().grammars.remove(0)
}

fn parse(source: &str) -> tree_sitter::Tree {
    let GrammarSource::Builtin(language) = grammar().source else { panic!("a builtin grammar") };
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&language.into()).expect("the bundled grammar must load");
    parser.parse(source, None).expect("parse")
}

fn kinds(tree: &tree_sitter::Tree) -> Vec<&'static str> {
    let mut found = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        found.push(node.kind());
        let mut cursor = node.walk();
        stack.extend(node.children(&mut cursor));
    }
    found
}

#[test]
fn the_manifest_names_the_extension() {
    let manifest = LuaExtension.manifest();
    assert_eq!(manifest.id, "lua");
    assert_eq!(manifest.name, "Lua");
    assert_eq!(manifest.schema_version, CURRENT_SCHEMA_VERSION);
}

#[test]
fn the_highlight_query_compiles_against_the_grammar() {
    let GrammarSource::Builtin(language) = grammar().source else { panic!("a builtin grammar") };
    let query = grammar().highlight_query.expect("a highlight query");
    tree_sitter::Query::new(&language.into(), &query).expect("the query must compile against its own grammar");
}

#[test]
fn every_node_kind_the_editor_is_told_about_exists_in_a_parse() {
    let found = kinds(&parse(SAMPLE));
    let node_kinds = grammar().node_kinds;
    for kind in node_kinds.scopes.iter().chain(&node_kinds.foldable).chain(node_kinds.import.iter()) {
        assert!(found.contains(&kind.as_str()), "{kind} is not a node of the sample's parse");
    }
}

#[test]
fn lua_files_are_recognized_by_extension() {
    let mut registry = Registry::new();
    registry.register(Box::new(LuaExtension)).unwrap();
    assert_eq!(registry.language_for_extension("lua").map(|l| l.language.id.as_str()), Some(LUA));
}

#[test]
fn the_build_tool_runs_files_and_the_server_is_looked_up_not_installed() {
    let contributions = LuaExtension.contributions();
    assert_eq!(contributions.build_tools[0].id, LUA_TOOL);
    assert!(contributions.build_tools[0].marker_files.iter().any(|m| m == ".luarc.json"));
    let server = &contributions.language_servers[0];
    assert_eq!(server.language_ids, [LUA]);
    assert_eq!(server.binary_name, "lua-language-server");
    assert!(server.install.is_none(), "the user installs it");
    assert_eq!(LuaExtension.capabilities(), [Capability::ProcessExec]);
}

#[test]
fn the_extension_registers_with_its_tool_and_server() {
    let mut registry = Registry::new();
    registry.register(Box::new(LuaExtension)).unwrap();
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("main.lua"), "print(1)\n").unwrap();
    let tool = registry.detect_build_tool_of(root.path(), "lua").expect("main.lua marks a Lua project");
    let run = RunSpec { entry_point: "main.lua".to_string(), ..RunSpec::default() };
    let command = tool.run_command(root.path(), &run).unwrap().unwrap();
    assert_eq!(command.args.last().map(String::as_str), Some("main.lua"));
    assert!(tool.parse_output_line("lua: main.lua:1: boom").is_some());
}

#[test]
fn a_script_gets_a_run_marker_through_the_extension_and_a_module_does_not() {
    let script = "print(\"hi\")\n";
    assert_eq!(LuaExtension.run_targets(LUA, &parse(script), script, Path::new("/p/hi.lua")).len(), 1);
    assert!(LuaExtension.run_targets(LUA, &parse(SAMPLE), SAMPLE, Path::new("/p/m.lua")).is_empty());
    assert!(LuaExtension.run_targets("python", &parse(script), script, Path::new("/p/hi.lua")).is_empty());
}

#[test]
fn a_rock_is_a_lua_project_whatever_its_name_and_version() {
    let mut registry = fg_extension::Registry::new();
    registry.register(Box::new(LuaExtension)).unwrap();
    let rock = tempfile::tempdir().unwrap();
    assert!(registry.detect_build_tool(rock.path()).is_none());
    std::fs::write(rock.path().join("inspect-3.1.3-0.rockspec"), "").unwrap();
    assert_eq!(registry.detect_build_tool(rock.path()).unwrap().id, LUA_TOOL);
}

#[test]
fn a_script_runs_in_a_project_that_is_not_luas() {
    let mut registry = fg_extension::Registry::new();
    registry.register(Box::new(LuaExtension)).unwrap();
    let project = tempfile::tempdir().unwrap();
    let script = project.path().join("tools/gen.lua").display().to_string();
    assert_eq!(registry.tool_to_run(project.path(), &script, None).unwrap().id, LUA_TOOL);
    assert!(registry.tool_to_run(project.path(), "com.example.App", None).is_none());
}
