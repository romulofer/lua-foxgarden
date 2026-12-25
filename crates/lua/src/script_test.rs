use super::*;

fn targets(source: &str) -> Vec<RunTarget> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_lua::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    script_target(&tree, source, Path::new("/p/main.lua"))
}

#[test]
fn a_script_gets_a_marker_on_its_first_statement_naming_the_file() {
    let found = targets("#!/usr/bin/env lua\n-- Says hello.\n\nlocal name = arg[1] or \"world\"\nprint(\"hello \" .. name)\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 3);
    assert_eq!(found[0].kind, RunKind::Main);
    assert_eq!(found[0].entry_point, "/p/main.lua");
    assert_eq!(found[0].label, "main.lua");
}

#[test]
fn a_module_returning_its_table_is_not_run() {
    assert!(targets("local M = {}\n\nfunction M.greet() end\n\nreturn M\n").is_empty());
}

#[test]
fn a_return_inside_a_function_does_not_make_a_module() {
    assert_eq!(targets("local function f()\n  return 1\nend\nprint(f())\n").len(), 1);
}

#[test]
fn an_empty_or_comment_only_file_has_nothing_to_run() {
    assert!(targets("").is_empty());
    assert!(targets("-- nothing yet\n--[[ still nothing ]]\n").is_empty());
}

#[test]
fn a_love_game_is_left_to_love() {
    assert!(targets("function love.load()\nend\n").is_empty());
    assert!(targets("local x = 1\nlove.draw = function()\nend\n").is_empty());
    assert!(targets("function love:quit()\nend\n").is_empty());
    assert_eq!(targets("local lovely = {}\nfunction lovely.load() end\n").len(), 1, "only the `love` table counts");
}

#[test]
fn any_lua_file_is_run_by_the_interpreter_and_nothing_else_is() {
    assert!(is_script_path("/p/tools/gen.lua"));
    assert!(!is_script_path("/p/game"), "a folder is a LÖVE game's entry point");
    assert!(!is_script_path("com.example.App"));
    assert!(!is_script_path(""));
}

#[test]
fn a_projects_main_file_is_run_unless_it_is_a_games() {
    let project = tempfile::tempdir().unwrap();
    assert_eq!(main_file(project.path()), None);

    let file = project.path().join("main.lua");
    std::fs::write(&file, "print('hello')\n").unwrap();
    let found = main_file(project.path()).unwrap();
    assert_eq!((found.entry_point, found.label.as_str()), (file.display().to_string(), "main.lua"));

    std::fs::write(project.path().join("conf.lua"), "function love.conf(t) end\n").unwrap();
    assert_eq!(main_file(project.path()), None, "its conf.lua is LÖVE's");
    std::fs::remove_file(project.path().join("conf.lua")).unwrap();
    std::fs::write(&file, "function love.draw() end\n").unwrap();
    assert_eq!(main_file(project.path()), None);
}

#[test]
fn a_test_is_the_script_it_is_in() {
    assert!(is_script_path("/p/spec/stack_spec.lua::a stack::pops v1.0"));
    assert!(!is_script_path("/p/notes.txt::a.lua"));
}
