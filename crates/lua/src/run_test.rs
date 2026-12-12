use super::*;

fn spec(entry_point: &str) -> RunSpec {
    RunSpec {
        entry_point: entry_point.to_string(),
        ..RunSpec::default()
    }
}

/// A `PATH` of one directory holding the given programs.
fn path_with(programs: &[&str]) -> (tempfile::TempDir, std::ffi::OsString) {
    let dir = tempfile::tempdir().unwrap();
    for program in programs {
        let file = if cfg!(windows) { format!("{program}.exe") } else { (*program).to_string() };
        std::fs::write(dir.path().join(file), "").unwrap();
    }
    let path = std::env::join_paths([dir.path()]).unwrap();
    (dir, path)
}

#[test]
fn plain_lua_on_the_path_is_preferred() {
    let (dir, path) = path_with(&["luajit", "lua5.4", "lua"]);
    let expected = dir.path().join(if cfg!(windows) { "lua.exe" } else { "lua" });
    assert_eq!(interpreter_on(Some(&path), &[]), expected);
}

#[test]
fn a_versioned_interpreter_is_found_when_there_is_no_plain_lua() {
    let (dir, path) = path_with(&["lua5.1", "lua5.4"]);
    let expected = dir.path().join(if cfg!(windows) { "lua5.4.exe" } else { "lua5.4" });
    assert_eq!(interpreter_on(Some(&path), &[]), expected);
}

#[test]
fn without_any_interpreter_the_plain_name_is_used() {
    let (_dir, path) = path_with(&[]);
    assert_eq!(interpreter_on(Some(&path), &[]), PathBuf::from("lua"));
    assert_eq!(interpreter_on(None, &[]), PathBuf::from("lua"));
}

#[test]
fn the_file_runs_unbuffered_with_options_before_it_and_arguments_after() {
    let run = RunSpec {
        vm_args: "-W".to_string(),
        program_args: "one two".to_string(),
        ..spec("/p/main.lua")
    };
    let command = command(Path::new("/p"), &run);
    assert_eq!(command.args, ["-e", UNBUFFERED_STDOUT, "-W", "/p/main.lua", "one", "two"]);
    assert_eq!(command.cwd, PathBuf::from("/p"));
}

#[test]
fn a_working_directory_and_environment_from_the_run_configuration_are_kept() {
    let run = RunSpec {
        working_dir: Some(PathBuf::from("/p/game")),
        env: vec![("LUA_PATH".to_string(), "./?.lua".to_string())],
        ..spec("/p/main.lua")
    };
    let command = command(Path::new("/p"), &run);
    assert_eq!(command.cwd, PathBuf::from("/p/game"));
    assert!(command.env.contains(&("LUA_PATH".to_string(), "./?.lua".to_string())));
}

#[test]
fn a_runtime_error_points_at_its_file_and_line() {
    let problem = parse_error_line("lua: /p/main.lua:3: attempt to call a nil value (local 'x')").unwrap();
    assert_eq!(problem.path, PathBuf::from("/p/main.lua"));
    assert_eq!(problem.line, 3);
    assert_eq!(problem.column, 1);
    assert_eq!(problem.severity, ProblemSeverity::Error);
    assert_eq!(problem.message, "attempt to call a nil value (local 'x')");
}

#[test]
fn a_syntax_error_and_another_interpreter_read_the_same_way() {
    let problem = parse_error_line("lua: /p/s.lua:2: ')' expected (to close '(' at line 1) near <eof>").unwrap();
    assert_eq!((problem.line, problem.message.as_str()), (2, "')' expected (to close '(' at line 1) near <eof>"));
    let problem = parse_error_line("luajit: ./lib/util.lua:14: attempt to index a nil value").unwrap();
    assert_eq!(problem.path, PathBuf::from("./lib/util.lua"));
    assert_eq!(problem.line, 14);
}

#[test]
fn the_interpreter_may_be_named_by_its_full_path() {
    let problem = parse_error_line("/usr/local/bin/lua: /p/main.lua:8: attempt to call a nil value").unwrap();
    assert_eq!((problem.path, problem.line), (PathBuf::from("/p/main.lua"), 8));
    let problem = parse_error_line(r"C:\Program Files\Lua\lua.exe: C:\game\main.lua:2: boom").unwrap();
    assert_eq!((problem.path, problem.line), (PathBuf::from(r"C:\game\main.lua"), 2));
}

#[test]
fn a_path_with_spaces_and_colons_is_kept_whole() {
    let problem = parse_error_line("lua: /my games/v1.lua: old/main.lua:7: boom").unwrap();
    assert_eq!(problem.path, PathBuf::from("/my games/v1.lua: old/main.lua"));
    assert_eq!(problem.line, 7);
    assert_eq!(problem.message, "boom");
}

#[test]
fn a_failed_busted_test_points_at_its_assertion() {
    let problem = parse_error_line("spec/calc_spec.lua:6: Expected objects to be the same.").unwrap();
    assert_eq!(problem.path, PathBuf::from("spec/calc_spec.lua"));
    assert_eq!(problem.line, 6);
    assert_eq!(problem.message, "Expected objects to be the same.");
}

#[test]
fn traceback_and_ordinary_output_are_not_problems() {
    for line in [
        "stack traceback:",
        "\t/p/main.lua:3: in main chunk",
        "\t[C]: in ?",
        "hello from main.lua:3: really",
        "lua: cannot open nope.lua",
        "warning: /p/main.lua:3: printed by the program itself",
        "Failure -> spec/calc_spec.lua @ 5",
        "see my file.lua:3: here",
        "",
    ] {
        assert!(parse_error_line(line).is_none(), "{line:?}");
    }
}

#[test]
fn the_declared_versions_interpreter_comes_before_plain_lua() {
    let (dir, path) = path_with(&["lua", "lua5.1", "lua5.4"]);
    let expected = dir.path().join(if cfg!(windows) { "lua5.1.exe" } else { "lua5.1" });
    assert_eq!(interpreter_on(Some(&path), &luarc::interpreters_for("Lua 5.1")), expected);
}

#[test]
fn a_declared_version_with_no_interpreter_of_its_own_falls_back_to_the_default_order() {
    let (dir, path) = path_with(&["lua5.4"]);
    let expected = dir.path().join(if cfg!(windows) { "lua5.4.exe" } else { "lua5.4" });
    assert_eq!(interpreter_on(Some(&path), &luarc::interpreters_for("LuaJIT")), expected);
}

#[test]
fn a_projects_luarc_picks_the_interpreter_the_run_starts() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join(".luarc.json"), r#"{ "runtime.version": "LuaJIT" }"#).unwrap();
    let (dir, path) = path_with(&["lua", "luajit"]);
    let declared = luarc::interpreters_for(&luarc::runtime_version(project.path()).unwrap());
    let expected = dir.path().join(if cfg!(windows) { "luajit.exe" } else { "luajit" });
    assert_eq!(interpreter_on(Some(&path), &declared), expected);
}
