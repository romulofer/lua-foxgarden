//! What a busted run says of its tests: busted prints one report, so the run
//! panel keeps the plain-text one and an output handler of our own
//! (`busted_report.lua`) writes the tests to a file beside it.
//!
//! The handler goes to busted on its command line (`-e`), so there is no
//! script to leave in a folder others can write to.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use fg_extension::{CommandSpec, TestCase, TestFailureLocation, TestOutcome};
use serde_json::Value;

use crate::busted::lua_pattern_escape;
use crate::run;

/// The variable that tells the handler where to write.
const REPORT_VARIABLE: &str = "FOXGARDEN_BUSTED_REPORT";
/// Ends the name of an error outside of any test: a file that does not load,
/// a block's `setup`.
const OUTSIDE: &str = "(outside of a test)";
/// Between a file and the pattern of one of its tests, in a [`failed_filter`].
const PATTERN: char = '\t';
/// The longest list of patterns: Windows takes a command line of 8,191
/// characters, and the handler is on it too. Beyond it whole files are run.
const LONGEST_PATTERNS: usize = 3_000;

/// The file a test run writes its report to: one per project, in the system's
/// temporary directory, so a run leaves nothing in the project.
pub(crate) fn report_path(project_root: &Path) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    project_root.hash(&mut hasher);
    std::env::temp_dir().join(format!("foxgarden-busted-{:016x}.json", hasher.finish()))
}

/// `busted`, a run of busted from `project_root`, with the handler. Removes the
/// report of the run before.
pub(crate) fn with_report(project_root: &Path, busted: CommandSpec) -> CommandSpec {
    let report = report_path(project_root);
    let _ = std::fs::remove_file(&report);
    busted.args(["-e".to_string(), handler(), "--output=foxgarden".to_string()]).env(REPORT_VARIABLE, report.display().to_string())
}

/// The handler on one line: a `.bat` file, which busted is on Windows, takes no
/// line break in an argument.
fn handler() -> String {
    include_str!("busted_report.lua").lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("--")).collect::<Vec<_>>().join(" ")
}

/// The tests of the last run, or none when it wrote no report.
pub(crate) fn results(project_root: &Path) -> Vec<TestCase> {
    std::fs::read(report_path(project_root)).map(|report| parse(&String::from_utf8_lossy(&report))).unwrap_or_default()
}

/// Parses one report; an unreadable one has no tests.
pub(crate) fn parse(report: &str) -> Vec<TestCase> {
    let tests: Vec<Value> = serde_json::from_str(report).unwrap_or_default();
    tests.iter().map(case).collect()
}

fn case(test: &Value) -> TestCase {
    let text = |key: &str| test.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let outcome = match test.get("status").and_then(Value::as_str) {
        Some("success") => TestOutcome::Passed,
        Some("pending") => TestOutcome::Skipped,
        Some("failure") => TestOutcome::Failed,
        _ => TestOutcome::Errored,
    };
    let (file, mut name) = (text("file"), text("name"));
    if test.get("test").and_then(Value::as_bool) != Some(true) {
        name = if name == file || name.is_empty() { OUTSIDE.to_string() } else { format!("{name} {OUTSIDE}") };
    }
    let failed = matches!(outcome, TestOutcome::Failed | TestOutcome::Errored);
    TestCase { classname: file, name, outcome, detail: failed.then(|| text("detail")) }
}

/// Where `case` failed: the first place its details name in a file of the
/// project. They hold the message, which mostly starts with one, then where the
/// error was raised, then where the test is.
pub(crate) fn failure_location(project_root: &Path, case: &TestCase) -> Option<TestFailureLocation> {
    case.detail.as_deref()?.lines().find_map(|line| {
        let problem = run::located(line, true)?;
        let path = project_root.join(&problem.path);
        (path.starts_with(project_root) && path.is_file()).then_some(TestFailureLocation { path, line: problem.line })
    })
}

/// The filter that runs `failed` again: a line for each, its file and the
/// pattern of its name, or the file alone for an error outside of the tests.
/// `None` when a test's file is not found.
pub(crate) fn failed_filter(project_root: &Path, failed: &[&TestCase]) -> Option<String> {
    let mut lines: Vec<String> = Vec::new();
    for case in failed {
        let file = &case.classname;
        if file.is_empty() || file.contains(['\n', PATTERN]) || !project_root.join(file).is_file() {
            return None;
        }
        let line = if case.name.ends_with(OUTSIDE) {
            file.clone()
        } else {
            let pattern = lua_pattern_escape(&case.name).replace(['\n', '\r', '\t'], "%s");
            format!("{file}{PATTERN}^{pattern}$")
        };
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// The files and the name patterns of a [`failed_filter`]; `None` for a filter
/// that is not one. busted holds every pattern against the tests of every file,
/// so once a file is to run whole there are none.
pub(crate) fn failed_tests(filter: &str) -> Option<(Vec<&str>, Vec<&str>)> {
    if !filter.contains(['\n', PATTERN]) {
        return None;
    }
    let (mut files, mut patterns, mut whole) = (Vec::new(), Vec::new(), false);
    for line in filter.lines() {
        let (file, pattern) = line.split_once(PATTERN).map_or((line, None), |(file, pattern)| (file, Some(pattern)));
        if !files.contains(&file) {
            files.push(file);
        }
        whole |= pattern.is_none();
        patterns.extend(pattern);
    }
    if whole || patterns.iter().map(|pattern| pattern.len()).sum::<usize>() > LONGEST_PATTERNS {
        patterns.clear();
    }
    Some((files, patterns))
}

#[cfg(test)]
#[path = "busted_report_test.rs"]
mod busted_report_test;
