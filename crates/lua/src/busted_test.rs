use super::*;

fn targets_in(source: &str, file: &str) -> Vec<RunTarget> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_lua::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    test_targets(&tree, source, Path::new(file))
}

fn summary(targets: &[RunTarget]) -> Vec<(usize, RunKind, &str, &str)> {
    targets.iter().map(|t| (t.line, t.kind, t.entry_point.as_str(), t.label.as_str())).collect()
}

const SPEC: &str = "\
local calc = require('calc')

describe('calc', function()
  it('adds two numbers', function()
    assert.are.equal(4, calc.add(2, 2))
  end)

  context(\"when dividing\", function()
    test('by zero fails', function() end)
  end)
end)
";

#[test]
fn blocks_and_tests_get_markers_named_by_their_blocks() {
    let found = targets_in(SPEC, "/p/spec/calc_spec.lua");
    assert_eq!(
        summary(&found),
        vec![
            (2, RunKind::Test, "/p/spec/calc_spec.lua::calc::", "calc"),
            (3, RunKind::SingleTest, "/p/spec/calc_spec.lua::calc::adds two numbers", "adds two numbers"),
            (7, RunKind::Test, "/p/spec/calc_spec.lua::calc::when dividing::", "when dividing"),
            (8, RunKind::SingleTest, "/p/spec/calc_spec.lua::calc::when dividing::by zero fails", "by zero fails"),
        ]
    );
}

#[test]
fn a_test_after_a_block_is_not_named_under_it() {
    let found = targets_in("describe('a', function()\n  it('x', function() end)\nend)\nit('y', function() end)\n", "/p/a_spec.lua");
    assert_eq!(found.last().unwrap().entry_point, "/p/a_spec.lua::y");
}

#[test]
fn pending_tests_and_names_built_at_run_time_get_no_marker() {
    let source = "\
describe('a', function()
  pending('later')
  it(name, function() end)
end)
describe(prefix .. 'b', function()
  it('hidden', function() end)
end)
";
    assert_eq!(summary(&targets_in(source, "/p/a_spec.lua")), vec![(0, RunKind::Test, "/p/a_spec.lua::a::", "a")]);
}

#[test]
fn escapes_and_long_strings_are_read_as_lua_reads_them() {
    let source = "describe(\"say \\\"hi\\\"\", function()\n  it([[keeps \\n as is]], function() end)\nend)\n";
    let found = targets_in(source, "/p/a_spec.lua");
    assert_eq!(found[0].label, "say \"hi\"");
    assert_eq!(found[1].label, "keeps \\n as is");
}

#[test]
fn calls_inside_helpers_and_tables_are_not_tests() {
    let source = "local function helper()\n  it('inside', function() end)\nend\nlocal t = { it('in a table') }\n";
    assert!(targets_in(source, "/p/a_spec.lua").is_empty());
}

#[test]
fn a_test_nested_far_deeper_than_the_stack_allows_is_found_without_overflowing() {
    let depth = 100_000;
    let source = format!("describe('d', function()\n{}it('deep', function() end){}\nend)", "do ".repeat(depth), " end".repeat(depth));
    let found = targets_in(&source, "/p/deep_spec.lua");
    assert_eq!(found.len(), 2);
    assert_eq!(found[1].entry_point, "/p/deep_spec.lua::d::deep");
}

#[test]
fn spec_files_are_named_so_or_kept_in_a_spec_folder() {
    assert!(is_spec_file(Path::new("/p/calc_spec.lua")));
    assert!(is_spec_file(Path::new("/p/spec/calc.lua")));
    assert!(is_spec_file(Path::new("/p/spec/unit/calc.lua")));
    assert!(!is_spec_file(Path::new("/p/src/calc.lua")));
    assert!(!is_spec_file(Path::new("/p/spec/fixture.txt")));
    assert!(!is_spec_file(Path::new("/p/inspector.lua")));
}

#[test]
fn the_file_filter_is_its_path_when_it_has_tests() {
    let file = Path::new("/p/spec/calc_spec.lua");
    assert_eq!(file_filter(file, &targets_in(SPEC, "/p/spec/calc_spec.lua")).as_deref(), Some("/p/spec/calc_spec.lua"));
    assert_eq!(file_filter(file, &[]), None);
}

fn args(spec: &CommandSpec) -> Vec<String> {
    // The report's handler is the same for every run.
    assert_eq!((spec.args[0].as_str(), spec.args[2].as_str()), ("-e", "--output=foxgarden"));
    spec.args[3..].to_vec()
}

#[test]
fn a_file_runs_on_its_own_named_from_the_project_root() {
    let spec = test_command(Path::new("/p"), "/p/spec/calc_spec.lua");
    assert_eq!(spec.cwd, PathBuf::from("/p"));
    assert_eq!(args(&spec), ["spec/calc_spec.lua"]);
}

#[test]
fn one_test_is_filtered_by_its_whole_name() {
    let spec = test_command(Path::new("/p"), "/p/spec/calc_spec.lua::calc::when dividing::by zero (1.5)");
    assert_eq!(args(&spec), ["--filter=^calc when dividing by zero %(1%.5%)$", "spec/calc_spec.lua"]);
}

#[test]
fn a_block_is_filtered_by_its_name_as_a_prefix() {
    let spec = test_command(Path::new("/p"), "/p/spec/calc_spec.lua::calc::when dividing::");
    assert_eq!(args(&spec), ["--filter=^calc when dividing ", "spec/calc_spec.lua"]);
}

#[test]
fn a_file_outside_the_project_keeps_its_path() {
    let spec = test_command(Path::new("/p"), "/elsewhere/a_spec.lua");
    assert_eq!(args(&spec).last().unwrap(), "/elsewhere/a_spec.lua");
}

#[test]
fn every_lua_pattern_character_is_escaped() {
    assert_eq!(lua_pattern_escape("^$()%.[]*+-?a b"), "%^%$%(%)%%%.%[%]%*%+%-%?a b");
}

#[test]
fn the_projects_own_busted_comes_first_then_path_then_luarocks_local() {
    let root = tempfile::tempdir().unwrap();
    let on_path = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let name = if cfg!(windows) { "busted.bat" } else { "busted" };
    let local = home.path().join(".luarocks/bin");
    std::fs::create_dir_all(&local).unwrap();
    std::fs::write(local.join(name), "").unwrap();
    let path = on_path.path().as_os_str();
    assert_eq!(busted_on(root.path(), Some(path), Some(home.path())), local.join(name));
    std::fs::write(on_path.path().join(name), "").unwrap();
    assert_eq!(busted_on(root.path(), Some(path), Some(home.path())), on_path.path().join(name));
    let own = root.path().join("lua_modules/bin");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join(name), "").unwrap();
    assert_eq!(busted_on(root.path(), Some(path), Some(home.path())), own.join(name));
    assert_eq!(busted_on(Path::new("/nowhere"), None, None), PathBuf::from("busted"));
}

#[test]
fn the_whole_project_runs_as_busted_finds_it() {
    let spec = project_test_command(Path::new("/p"));
    assert_eq!(spec.cwd, PathBuf::from("/p"));
    assert!(args(&spec).is_empty());
}

#[test]
fn failed_tests_run_again_by_name_in_their_files() {
    let spec = test_command(Path::new("/p"), "spec/a_spec.lua\t^a adds$\nspec/b_spec.lua\t^b%-c$\nspec/a_spec.lua\t^a::b$");
    assert_eq!(args(&spec), ["--filter=^a adds$", "--filter=^b%-c$", "--filter=^a::b$", "spec/a_spec.lua", "spec/b_spec.lua"]);
}

#[test]
fn a_file_that_did_not_load_runs_again_whole_with_the_files_of_the_other_tests() {
    let spec = test_command(Path::new("/p"), "spec/a_spec.lua\t^a adds$\nspec/b_spec.lua");
    assert_eq!(args(&spec), ["spec/a_spec.lua", "spec/b_spec.lua"]);
}
