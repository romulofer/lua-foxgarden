//! The Lua version a project declares for lua-language-server, in
//! `.luarc.json` (or `.luarc.jsonc`) at its root: `runtime.version`, written
//! nested (`{"runtime": {"version": "Lua 5.4"}}`), as one dotted key
//! (`{"runtime.version": "Lua 5.4"}`) or with the settings prefix
//! (`{"Lua.runtime.version": "Lua 5.4"}`). The server reads the file as JSON
//! with comments and trailing commas, so this does too.

use std::path::Path;

use serde_json::Value;

/// Config file names, in the order lua-language-server looks for them.
const FILES: [&str; 2] = [".luarc.json", ".luarc.jsonc"];

/// Interpreter names that run the version `version` names (a
/// `runtime.version` value: `Lua 5.1` to `Lua 5.5`, or `LuaJIT`), best first:
/// the dotted name Linux distributions and Homebrew install, then the
/// undotted one LuaBinaries ships on Windows. Empty for a value it does not
/// know.
pub(crate) fn interpreters_for(version: &str) -> Vec<String> {
    let version = version.trim();
    if version.eq_ignore_ascii_case("luajit") {
        return vec!["luajit".to_string()];
    }
    let Some(number) = version.strip_prefix("Lua ").map(str::trim) else {
        return Vec::new();
    };
    let Some((major, minor)) = number.split_once('.') else {
        return Vec::new();
    };
    if major.is_empty() || minor.is_empty() || !(major.chars().chain(minor.chars())).all(|c| c.is_ascii_digit()) {
        return Vec::new();
    }
    vec![format!("lua{major}.{minor}"), format!("lua{major}{minor}")]
}

/// The `runtime.version` declared at `project_root`, if a config file there
/// declares one. A file that does not parse declares nothing, as for the
/// server.
pub(crate) fn runtime_version(project_root: &Path) -> Option<String> {
    FILES.iter().find_map(|name| {
        let text = std::fs::read_to_string(project_root.join(name)).ok()?;
        version_in(&text)
    })
}

pub(crate) fn version_in(text: &str) -> Option<String> {
    let config: Value = serde_json::from_str(&strip_jsonc(text)).ok()?;
    let nested = |root: &Value| root.get("runtime")?.get("version")?.as_str().map(str::to_string);
    config
        .get("runtime.version")
        .or_else(|| config.get("Lua.runtime.version"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| nested(&config))
        .or_else(|| config.get("Lua").and_then(nested))
}

/// `text` with its `//` and `/* */` comments blanked out and the commas
/// before a closing `}` or `]` dropped, so it parses as plain JSON. Strings
/// are left as they are, `"//"` in one included.
fn strip_jsonc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    // Where a comma waits to be written: dropped if the next token closes.
    let mut pending_comma: Option<usize> = None;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                flush_comma(&mut out, &mut pending_comma);
                out.push(c);
                while let Some(c) = chars.next() {
                    out.push(c);
                    match c {
                        '\\' => {
                            if let Some(escaped) = chars.next() {
                                out.push(escaped);
                            }
                        }
                        '"' => break,
                        _ => {}
                    }
                }
            }
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
                out.push(' ');
            }
            ',' => {
                flush_comma(&mut out, &mut pending_comma);
                pending_comma = Some(out.len());
            }
            '}' | ']' => {
                pending_comma = None;
                out.push(c);
            }
            c if c.is_whitespace() => out.push(c),
            c => {
                flush_comma(&mut out, &mut pending_comma);
                out.push(c);
            }
        }
    }
    out
}

/// Writes a waiting comma back where it stood, now that a token follows it.
fn flush_comma(out: &mut String, pending: &mut Option<usize>) {
    if let Some(at) = pending.take() {
        out.insert(at, ',');
    }
}

#[cfg(test)]
#[path = "luarc_test.rs"]
mod luarc_test;
