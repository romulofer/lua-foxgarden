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
