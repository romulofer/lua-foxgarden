//! Finding whether a Lua file is a script to run, and the line its ▶ goes
//! beside.
//!
//! Lua has no main-guard idiom: any chunk runs top to bottom. What tells a
//! script from a module is that a module ends by returning its table
//! (`return M`) for `require` to hand over, so a file with a top-level
//! `return` is read as a module and gets no marker.
//!
//! Syntactic, from the tree the editor already parsed, so the marker is there
//! the instant the file opens.

use std::path::Path;

use fg_extension::{RunKind, RunTarget, interpreter_of_file};
use tree_sitter::{Node, Tree};

use crate::busted::SEPARATOR;
use crate::run::INTERPRETERS;

/// The marker for `file`, on its first statement, when it is a script.
pub(crate) fn script_target(tree: &Tree, source: &str, file: &Path) -> Vec<RunTarget> {
    let root = tree.root_node();
    let mut cursor = root.walk();
    let statements: Vec<Node> = root
        .named_children(&mut cursor)
        .filter(|node| !matches!(node.kind(), "hash_bang_line" | "comment"))
        .collect();
    let Some(first) = statements.first() else { return Vec::new() };
    if statements.iter().any(|node| node.kind() == "return_statement" || defines_love_callback(*node, source)) {
        return Vec::new();
    }
    vec![target(file, first.start_position().row)]
}

fn target(file: &Path, line: usize) -> RunTarget {
    RunTarget {
        line,
        kind: RunKind::Main,
        entry_point: file.display().to_string(),
        label: file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
    }
}

/// Whether `entry_point` is one of [`script_target`]'s, or a test in one: a Lua
/// file, which any interpreter runs, in a project of any kind.
pub(crate) fn is_script_path(entry_point: &str) -> bool {
    let file = entry_point.split(SEPARATOR).next().unwrap_or_default();
    match Path::new(file).extension() {
        Some(extension) => extension == "lua",
        None => interpreter_of_file(Path::new(file)).is_some_and(|name| INTERPRETERS.contains(&name.as_str())),
    }
}

/// The project's `main.lua`, unless it is a game's: that one is LÖVE's to run.
pub(crate) fn main_file(project_root: &Path) -> Option<RunTarget> {
    let file = project_root.join("main.lua");
    let source = std::fs::read_to_string(&file).ok()?;
    let conf = std::fs::read_to_string(project_root.join("conf.lua")).unwrap_or_default();
    (!source.contains("love.") && !conf.contains("love.")).then(|| target(&file, 0))
}

/// `function love.load()` or `love.draw = function() ... end` at top level:
/// a LÖVE game's callbacks, which `love` calls and plain `lua` cannot run
/// (it has no `love` table). The LÖVE extension marks those files itself.
fn defines_love_callback(statement: Node, source: &str) -> bool {
    let name = match statement.kind() {
        "function_declaration" => statement.child_by_field_name("name"),
        "assignment_statement" => statement.named_child(0).and_then(|list| list.child_by_field_name("name")),
        _ => None,
    };
    name.filter(|name| matches!(name.kind(), "dot_index_expression" | "method_index_expression"))
        .and_then(|name| name.child_by_field_name("table"))
        .is_some_and(|table| &source[table.byte_range()] == "love")
}

#[cfg(test)]
#[path = "script_test.rs"]
mod script_test;
