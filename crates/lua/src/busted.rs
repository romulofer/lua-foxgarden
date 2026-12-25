//! busted, the Lua test framework: the tests in a spec file for the run
//! gutter, and the process that runs them.
//!
//! A spec file is a chain of calls, `describe("name", function() ... end)`
//! holding `it("name", function() ... end)`. busted names each test by its
//! blocks' names and its own, joined by spaces (`calc adds two numbers`), and
//! `--filter` takes a Lua pattern matched against that name, which is how one
//! test or one block is run on its own.
//!
//! Syntactic, like [`crate::script`], so the markers are there the instant
//! the file opens. The entry point is `<file>::<outer>::<inner>` for one test;
//! a block's ends with an empty part (`<file>::<outer>::`), which runs every
//! test whose name starts with the block's; the file's alone runs the file.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use fg_extension::{CommandSpec, RunKind, RunTarget, Walk, walk_tree};
use tree_sitter::{Node, Tree};

use crate::busted_report;

/// Calls that open a block of tests; `insulate` and `expose` also say how the
/// block shares global state, which does not change how it is named.
const GROUPS: [&str; 4] = ["describe", "context", "insulate", "expose"];
/// Calls that are one test. `pending` is left out: it has nothing to run.
const TESTS: [&str; 3] = ["it", "spec", "test"];
/// What separates the parts of an entry point.
pub(crate) const SEPARATOR: &str = "::";

/// Whether busted would read `file` as a spec: its name holds `_spec`
/// (busted's default `--pattern`), or it sits in a `spec` folder, where
/// projects that change the pattern keep their tests.
pub(crate) fn is_spec_file(file: &Path) -> bool {
    let is_lua = file.extension().is_some_and(|ext| ext == "lua");
    let named = file.file_stem().and_then(OsStr::to_str).is_some_and(|stem| stem.contains("_spec"));
    let in_spec_folder = file.parent().is_some_and(|dir| dir.components().any(|part| part.as_os_str() == "spec"));
    is_lua && (named || in_spec_folder)
}

/// The markers for spec file `file`, in source order: one on each block and
/// each test whose name, and whose blocks' names, are written as strings.
pub(crate) fn test_targets(tree: &Tree, source: &str, file: &Path) -> Vec<RunTarget> {
    let path = file.display().to_string();
    let mut out = Vec::new();
    // Each open block with its depth: a node at or above a block's depth is
    // past that block's function.
    let mut groups: Vec<(usize, String)> = Vec::new();
    walk_tree(tree.root_node(), |node, depth| {
        if depth > 0 && !can_hold_tests(node.kind()) {
            return Walk::Skip;
        }
        while groups.last().is_some_and(|(open_at, _)| *open_at >= depth) {
            groups.pop();
        }
        if node.kind() != "function_call" {
            return Walk::Descend;
        }
        let Some(callee) = node.child_by_field_name("name").map(|name| &source[name.byte_range()]) else {
            return Walk::Skip;
        };
        let is_group = GROUPS.contains(&callee);
        if !is_group && !TESTS.contains(&callee) {
            return Walk::Skip;
        }
        // A name built at run time cannot be filtered on, nor can the tests
        // inside a block named that way.
        let Some(name) = node.child_by_field_name("arguments").and_then(|args| literal_name(args, source)) else {
            return Walk::Skip;
        };
        let mut parts: Vec<&str> = vec![&path];
        parts.extend(groups.iter().map(|(_, group)| group.as_str()));
        parts.push(&name);
        if is_group {
            parts.push("");
        }
        out.push(RunTarget {
            line: node.start_position().row,
            kind: if is_group { RunKind::Test } else { RunKind::SingleTest },
            entry_point: parts.join(SEPARATOR),
            label: name.clone(),
        });
        if is_group {
            groups.push((depth, name));
            Walk::Descend
        } else {
            Walk::Skip
        }
    });
    out
}

/// Kinds a test call can sit under: the file's statements and the body of
/// another call's function. Anything else (a table, a local function) is not
/// looked into, so the walk follows the file's test structure rather than its
/// size.
fn can_hold_tests(kind: &str) -> bool {
    matches!(kind, "chunk" | "block" | "do_statement" | "function_call" | "arguments" | "function_definition")
}

/// The first argument's text when it is a string literal, its common escapes
/// read as Lua reads them.
fn literal_name(arguments: Node, source: &str) -> Option<String> {
    let first = arguments.named_child(0).filter(|node| node.kind() == "string")?;
    let raw = first.child_by_field_name("content").map_or("", |content| &source[content.byte_range()]);
    let long_bracket = first.child_by_field_name("start").is_some_and(|start| start.kind() == "[[");
    Some(if long_bracket { raw.to_string() } else { unescape(raw) })
}

fn unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

/// The test filter that runs all of `file`: its path alone.
pub(crate) fn file_filter(file: &Path, targets: &[RunTarget]) -> Option<String> {
    targets.iter().any(|target| target.kind != RunKind::Main).then(|| file.display().to_string())
}

/// The process that runs the tests `filter` names (an entry point of
/// [`test_targets`], a file's path, or the tests that failed, from
/// [`busted_report::failed_filter`]), from the project root, where busted
/// reads the project's `.busted`. Output is busted's plain-text one: the run
/// panel paints no terminal colors.
///
/// The file is named relative to the project root when it is inside it: Lua
/// shortens a long chunk name to its last 60 or so characters
/// (`...ects/game/spec/calc_spec.lua:6:`), which would leave the errors busted
/// prints pointing nowhere.
pub(crate) fn test_command(project_root: &Path, filter: &str) -> CommandSpec {
    if let Some((files, patterns)) = busted_report::failed_tests(filter) {
        return project_test_command(project_root).args(patterns.iter().map(|pattern| format!("--filter={pattern}"))).args(files);
    }
    let mut parts = filter.split(SEPARATOR);
    let file = Path::new(parts.next().unwrap_or_default());
    let file = file.strip_prefix(project_root).unwrap_or(file).to_path_buf();
    let names: Vec<&str> = parts.collect();
    let mut spec = project_test_command(project_root);
    if let Some((last, blocks)) = names.split_last() {
        let pattern = if last.is_empty() {
            format!("^{} ", lua_pattern_escape(&blocks.join(" ")))
        } else {
            format!("^{}$", lua_pattern_escape(&names.join(" ")))
        };
        spec = spec.arg(format!("--filter={pattern}"));
    }
    spec.arg(file.display().to_string())
}

/// The process that runs all of the project's tests: busted's own choice of
/// files, the `spec` folder unless the project's `.busted` says otherwise.
pub(crate) fn project_test_command(project_root: &Path) -> CommandSpec {
    busted_report::with_report(project_root, CommandSpec::new(busted(project_root), project_root.to_path_buf()))
}

/// `text` as a Lua pattern that matches only itself.
pub(crate) fn lua_pattern_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if "^$()%.[]*+-?".contains(ch) {
            out.push('%');
        }
        out.push(ch);
    }
    out
}

/// busted for `project_root`: the project's own (`luarocks --tree lua_modules`
/// puts it in `lua_modules/bin`), else the first on `PATH`, else the one
/// `luarocks --local` installs, which a desktop session's `PATH` often lacks,
/// else plain `busted`, so a machine without it fails with a message that
/// names the program.
pub(crate) fn busted(project_root: &Path) -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    busted_on(project_root, std::env::var_os("PATH").as_deref(), home.as_deref())
}

pub(crate) fn busted_on(project_root: &Path, path: Option<&OsStr>, home: Option<&Path>) -> PathBuf {
    let file = if cfg!(windows) { "busted.bat" } else { "busted" };
    let mut dirs = vec![project_root.join("lua_modules").join("bin")];
    dirs.extend(path.map(|path| std::env::split_paths(path).collect::<Vec<_>>()).unwrap_or_default());
    dirs.extend(home.map(|home| home.join(".luarocks").join("bin")));
    dirs.iter().map(|dir| dir.join(file)).find(|candidate| candidate.is_file()).unwrap_or_else(|| PathBuf::from("busted"))
}

#[cfg(test)]
#[path = "busted_test.rs"]
mod busted_test;
