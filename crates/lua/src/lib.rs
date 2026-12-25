//! Lua support for FoxGarden, as an extension.
//!
//! Contributes the language (`.lua`), its tree-sitter grammar with a
//! highlight query, its file icon, a build tool that runs a file with the Lua
//! interpreter on `PATH`, a run marker on scripts, markers on busted's tests
//! in spec files with the busted run behind them and its results, and lua-language-server
//! (LuaLS) as its language server.

use std::path::Path;

use fg_extension::{
    BuildProblem, BuildTask, BuildToolContribution, Capability, CommandSpec, CommentTokens, Contributions, Extension, ExtensionManifest, FileIcon,
    GrammarContribution, GrammarSource, LanguageContribution, LanguageId, LanguageServerContribution, NodeKinds, RunSpec, RunTarget, TestCase,
    TestFailureLocation, CURRENT_SCHEMA_VERSION,
};

mod busted;
mod busted_report;
mod luarc;
mod run;
mod script;

pub const LUA: &str = "lua";
/// The build tool that runs a Lua project: there is nothing to build, so it
/// only launches files.
pub const LUA_TOOL: &str = "lua";
/// lua-language-server, installed by the user (it is not bundled) and looked
/// up on `PATH` by [`LUA_LS_BINARY`] unless Settings names a path.
pub const LUA_LS: &str = "lua-language-server";
pub const LUA_LS_BINARY: &str = "lua-language-server";

/// Files that say a folder is a Lua project: LuaLS's, luacheck's, busted's and
/// StyLua's configuration, the usual entry files, and LuaRocks' package file,
/// which has the name and version of the package in its own.
const MARKER_FILES: [&str; 9] =
    [".luarc.json", ".luarc.jsonc", ".luacheckrc", ".busted", "stylua.toml", ".stylua.toml", "main.lua", "init.lua", "*.rockspec"];

pub struct LuaExtension;

impl Extension for LuaExtension {
    fn manifest(&self) -> ExtensionManifest {
        ExtensionManifest {
            id: "lua".to_string(),
            name: "Lua".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            schema_version: CURRENT_SCHEMA_VERSION,
        }
    }

    /// The interpreter is a program this extension starts.
    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::ProcessExec]
    }

    fn contributions(&self) -> Contributions {
        Contributions {
            build_tools: vec![BuildToolContribution {
                id: LUA_TOOL.to_string(),
                display_name: "Lua".to_string(),
                marker_files: MARKER_FILES.map(str::to_string).to_vec(),
            }],
            languages: vec![LanguageContribution {
                id: LanguageId::from(LUA),
                display_name: "Lua".to_string(),
                file_extensions: vec!["lua".to_string()],
                filename_patterns: Vec::new(),
                comments: CommentTokens { line: Some("--".to_string()), block: Some(("--[[".to_string(), "]]".to_string())) },
            }],
            grammars: vec![GrammarContribution {
                language_id: LUA.to_string(),
                source: GrammarSource::Builtin(tree_sitter_lua::LANGUAGE),
                highlight_query: Some(include_str!("../queries/highlights_lua.scm").to_string()),
                node_kinds: node_kinds(),
            }],
            language_servers: vec![LanguageServerContribution {
                id: LUA_LS.to_string(),
                display_name: "Lua Language Server".to_string(),
                language_ids: vec![LUA.to_string()],
                binary_name: LUA_LS_BINARY.to_string(),
                args: Vec::new(),
                initialization_options: None,
                install: None,
                virtual_documents: None,
                host_runtime: None,
            }],
            // The Nerd Fonts Seti Lua glyph.
            file_icons: vec![FileIcon { language_id: LUA.to_string(), glyph: '\u{e620}' }],
            ..Contributions::default()
        }
    }

    fn run_targets(&self, language_id: &str, tree: &tree_sitter::Tree, source: &str, file: &Path) -> Vec<RunTarget> {
        if language_id != LUA {
            return Vec::new();
        }
        // A spec file is busted's to run: plain `lua` has no `describe`.
        if busted::is_spec_file(file) {
            return busted::test_targets(tree, source, file);
        }
        script::script_target(tree, source, file)
    }

    fn build_command(&self, tool_id: &str, project_root: &Path, task: BuildTask) -> Option<CommandSpec> {
        (tool_id == LUA_TOOL && task == BuildTask::Test).then(|| busted::project_test_command(project_root))
    }

    fn file_test_filter(&self, file: &Path, targets: &[RunTarget]) -> Option<String> {
        busted::file_filter(file, targets)
    }

    fn test_command(&self, tool_id: &str, project_root: &Path, filter: &str) -> Option<CommandSpec> {
        (tool_id == LUA_TOOL).then(|| busted::test_command(project_root, filter))
    }

    fn test_results(&self, tool_id: &str, project_root: &Path) -> Vec<TestCase> {
        if tool_id == LUA_TOOL { busted_report::results(project_root) } else { Vec::new() }
    }

    fn test_failure_location(&self, tool_id: &str, project_root: &Path, case: &TestCase) -> Option<TestFailureLocation> {
        (tool_id == LUA_TOOL).then(|| busted_report::failure_location(project_root, case)).flatten()
    }

    fn failed_tests_filter(&self, tool_id: &str, project_root: &Path, failed: &[&TestCase], _ran: Option<&str>) -> Option<String> {
        (tool_id == LUA_TOOL).then(|| busted_report::failed_filter(project_root, failed)).flatten()
    }

    fn run_tool(&self, _project_root: &Path, entry_point: &str) -> Option<String> {
        script::is_script_path(entry_point).then(|| LUA_TOOL.to_string())
    }

    fn project_entry_points(&self, project_root: &Path) -> Vec<RunTarget> {
        script::main_file(project_root).into_iter().collect()
    }

    fn run_command(&self, tool_id: &str, project_root: &Path, run: &RunSpec) -> Option<Result<CommandSpec, String>> {
        (tool_id == LUA_TOOL).then(|| Ok(run::command(project_root, run)))
    }

    fn parse_build_output_line(&self, tool_id: &str, line: &str) -> Option<BuildProblem> {
        (tool_id == LUA_TOOL).then(|| run::parse_error_line(line)).flatten()
    }
}

/// Lua has no import statement (`require` is a function call), so there is no
/// import block to fold.
fn node_kinds() -> NodeKinds {
    NodeKinds {
        scopes: vec!["function_declaration".to_string()],
        foldable: vec!["block".to_string()],
        import: None,
    }
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;
