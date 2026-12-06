//! Lua support for FoxGarden, as an extension.
//!
//! A scaffold: it contributes the language (`.lua`), its tree-sitter grammar
//! with a highlight query, and its file icon. A build tool, run markers and a
//! language server are still to come.

use fg_extension::{
    CommentTokens, Contributions, Extension, ExtensionManifest, FileIcon, GrammarContribution, GrammarSource, LanguageContribution, LanguageId,
    NodeKinds, CURRENT_SCHEMA_VERSION,
};

pub const LUA: &str = "lua";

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

    fn contributions(&self) -> Contributions {
        Contributions {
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
            // The Nerd Fonts Seti Lua glyph.
            file_icons: vec![FileIcon { language_id: LUA.to_string(), glyph: '\u{e620}' }],
            ..Contributions::default()
        }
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
