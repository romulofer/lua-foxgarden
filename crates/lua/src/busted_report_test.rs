use super::*;

/// What the handler writes for a passing, a failing, a pending and a broken
/// test, a block whose `setup` fails and a file that does not load.
const REPORT: &str = r#"[
{"status":"success","test":true,"name":"calc adds","file":"spec/calc_spec.lua","detail":""},
{"status":"failure","test":true,"name":"calc sub-tracts 100%","file":"spec/calc_spec.lua","detail":"spec/calc_spec.lua:6: Expected objects to be equal.\u000aPassed in:\u000a(number) 1\u000aspec/calc_spec.lua:6: \u000aspec/calc_spec.lua:5: "},
{"status":"pending","test":true,"name":"calc later","file":"spec/calc_spec.lua","detail":""},
{"status":"error","test":true,"name":"calc breaks","file":"spec/calc_spec.lua","detail":"src/calc.lua:3: boom\u000asrc/calc.lua:3: \u000aspec/calc_spec.lua:9: "},
{"status":"error","test":false,"name":"block","file":"spec/setup_spec.lua","detail":"no location"},
{"status":"error","test":false,"name":"spec/broken_spec.lua","file":"spec/broken_spec.lua","detail":"spec/broken_spec.lua:1: unexpected symbol"}
]"#;

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for file in ["spec/calc_spec.lua", "spec/setup_spec.lua", "spec/broken_spec.lua", "src/calc.lua"] {
        std::fs::create_dir_all(dir.path().join(file).parent().unwrap()).unwrap();
        std::fs::write(dir.path().join(file), "").unwrap();
    }
    dir
}

#[test]
fn every_test_is_read_with_its_outcome() {
    let cases = parse(REPORT);
    let read: Vec<_> = cases.iter().map(|case| (case.classname.as_str(), case.name.as_str(), case.outcome)).collect();
    assert_eq!(
        read,
        [
            ("spec/calc_spec.lua", "calc adds", TestOutcome::Passed),
            ("spec/calc_spec.lua", "calc sub-tracts 100%", TestOutcome::Failed),
            ("spec/calc_spec.lua", "calc later", TestOutcome::Skipped),
            ("spec/calc_spec.lua", "calc breaks", TestOutcome::Errored),
            ("spec/setup_spec.lua", "block (outside of a test)", TestOutcome::Errored),
            ("spec/broken_spec.lua", "(outside of a test)", TestOutcome::Errored),
        ]
    );
    assert_eq!(cases[0].detail, None);
    assert!(parse("not json").is_empty());
}

#[test]
fn a_failure_points_at_the_first_place_it_names_in_the_project() {
    let dir = project();
    let cases = parse(REPORT);
    let at = |case: &TestCase| failure_location(dir.path(), case).map(|at| (at.path.strip_prefix(dir.path()).unwrap().to_path_buf(), at.line));
    assert_eq!(at(&cases[1]), Some((PathBuf::from("spec/calc_spec.lua"), 6)));
    assert_eq!(at(&cases[3]), Some((PathBuf::from("src/calc.lua"), 3)));
    assert_eq!(at(&cases[0]), None);
    assert_eq!(at(&cases[4]), None);
    let inside_a_library = TestCase { detail: Some("/usr/share/lua/luassert/assert.lua:9: x\nspec/calc_spec.lua:5: ".to_string()), ..cases[1].clone() };
    assert_eq!(at(&inside_a_library), Some((PathBuf::from("spec/calc_spec.lua"), 5)));
}

#[test]
fn failed_tests_are_named_by_their_file_and_a_pattern_of_their_name() {
    let dir = project();
    let cases = parse(REPORT);
    assert_eq!(
        failed_filter(dir.path(), &[&cases[1], &cases[3], &cases[1], &cases[5]]).as_deref(),
        Some("spec/calc_spec.lua\t^calc sub%-tracts 100%%$\nspec/calc_spec.lua\t^calc breaks$\nspec/broken_spec.lua")
    );
    assert_eq!(failed_filter(dir.path(), &[]), None);
    let gone = TestCase { classname: "spec/gone_spec.lua".to_string(), ..cases[1].clone() };
    assert_eq!(failed_filter(dir.path(), &[&cases[1], &gone]), None);
}

#[test]
fn a_filter_of_a_marker_is_not_a_list_of_failed_tests() {
    assert_eq!(failed_tests("/p/spec/calc_spec.lua"), None);
    assert_eq!(failed_tests("/p/spec/calc_spec.lua::calc::adds"), None);
}

#[test]
fn too_many_failed_tests_for_a_command_line_run_their_files_whole() {
    let filter: Vec<String> = (0..200).map(|n| format!("spec/a_spec.lua\t^a test with a longer name {n}$")).collect();
    assert_eq!(failed_tests(&filter.join("\n")), Some((vec!["spec/a_spec.lua"], Vec::new())));
}

#[test]
fn the_handler_is_one_line_a_batch_file_takes_and_the_last_report_is_removed() {
    let dir = project();
    std::fs::write(report_path(dir.path()), REPORT).unwrap();
    assert_eq!(results(dir.path()).len(), 6);
    let spec = with_report(dir.path(), CommandSpec::new("busted", dir.path()));
    assert!(results(dir.path()).is_empty());
    assert!(!spec.args[1].contains(['\n', '"']), "{}", spec.args[1]);
    assert!(!spec.args[1].contains("-- "), "{}", spec.args[1]);
    assert_eq!(spec.env, [(REPORT_VARIABLE.to_string(), report_path(dir.path()).display().to_string())]);
}

/// Needs busted on `PATH`:
/// `cargo test real_busted -- --ignored`
#[test]
#[ignore]
fn real_busted_reports_its_tests_and_runs_the_failed_ones_again() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("spec")).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/calc.lua"), "return {\n  boom = function() error('boom \"é\"') end,\n}\n").unwrap();
    std::fs::write(
        root.join("spec/calc_spec.lua"),
        "describe('calc (a|b)', function()
  it('adds', function() assert.are.equal(1, 1) end)
  it('adds 100% of a::b', function()
    assert.are.equal(1, 2)
  end)
  describe('inner', function()
    it('breaks', function() dofile('src/calc.lua').boom() end)
    it('throws a table', function() error({ code = 1 }) end)
  end)
  pending('later')
end)
it('adds', function() assert.is_true(false) end)
",
    )
    .unwrap();
    std::fs::write(root.join("spec/fine_spec.lua"), "it('is fine', function() end)\n").unwrap();
    let run = |spec: CommandSpec| {
        let output = std::process::Command::new(&spec.program).args(&spec.args).current_dir(&spec.cwd).envs(spec.env.iter().cloned()).output().unwrap();
        let printed = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
        let mut cases = results(root);
        cases.sort_by(|a, b| (&a.classname, &a.name).cmp(&(&b.classname, &b.name)));
        (printed, cases)
    };
    let names = |cases: &[TestCase]| cases.iter().map(|case| format!("{}: {:?}", case.name, case.outcome)).collect::<Vec<_>>();

    let (printed, cases) = run(crate::busted::project_test_command(root));
    assert!(printed.contains("2 successes / "), "the plain-text report is still printed: {printed}");
    assert!(printed.contains("Failure -> "), "{printed}");
    let failing = [
        "adds: Failed",
        "calc (a|b) adds 100% of a::b: Failed",
        "calc (a|b) inner breaks: Errored",
        "calc (a|b) inner throws a table: Errored",
    ];
    assert_eq!(
        names(&cases),
        [failing[0], "calc (a|b) adds: Passed", failing[1], failing[2], failing[3], "calc (a|b) later: Skipped", "is fine: Passed"]
    );
    let failed: Vec<&TestCase> = cases.iter().filter(|case| case.detail.is_some()).collect();
    let lines: Vec<_> = failed.iter().map(|case| failure_location(root, case).map(|at| (at.path.strip_prefix(root).unwrap().display().to_string(), at.line))).collect();
    let in_spec = |line| Some(("spec/calc_spec.lua".to_string(), line));
    assert_eq!(lines, [in_spec(12), in_spec(4), Some(("src/calc.lua".to_string(), 2)), in_spec(8)]);

    let filter = failed_filter(root, &failed).unwrap();
    let (_, again) = run(crate::busted::test_command(root, &filter));
    assert_eq!(names(&again), failing);

    std::fs::write(root.join("spec/calc_spec.lua"), "local = 1\n").unwrap();
    let (printed, cases) = run(crate::busted::project_test_command(root));
    assert_eq!(names(&cases), ["(outside of a test): Errored", "is fine: Passed"], "{printed}");
    assert_eq!(failure_location(root, &cases[0]).unwrap().line, 1);
    let filter = failed_filter(root, &[&cases[0]]).unwrap();
    assert_eq!(names(&run(crate::busted::test_command(root, &filter)).1), ["(outside of a test): Errored"]);
}
