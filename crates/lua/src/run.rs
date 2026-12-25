//! Running a Lua file: the interpreter to run it with, the process that
//! launches it, and the error line the interpreter prints when it fails.
//!
//! There is nothing to compile, so a run starts the file at once.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use fg_extension::{BuildProblem, CommandSpec, ProblemSeverity, RunSpec};

use crate::luarc;

/// Interpreter names looked for on `PATH`, in order: the plain `lua` the user
/// chose as their default first, then the versioned names distributions
/// install without a plain one (Debian and Ubuntu ship `lua5.4`, and only
/// make `lua` an alternative when asked to).
pub(crate) const INTERPRETERS: [&str; 7] = ["lua", "lua5.5", "lua5.4", "luajit", "lua5.3", "lua5.2", "lua5.1"];

/// Lua's `print` writes through C's `stdout`, which is fully buffered on a
/// pipe: without this, the run panel would show nothing until the program
/// ends. Runs before the script, in every Lua since 5.1 and in LuaJIT.
const UNBUFFERED_STDOUT: &str = "io.stdout:setvbuf('no')";

/// The interpreter to run `project_root`'s Lua with: one for the version its
/// `.luarc.json` declares (`runtime.version`), else the first of
/// [`INTERPRETERS`] found on `PATH`, else plain `lua`, so a machine without
/// Lua fails with a message that names the program it could not find. A
/// declared version with no interpreter of its own on `PATH` falls back to
/// the default order: running the script with another Lua says more than
/// not running it.
pub(crate) fn interpreter(project_root: &Path) -> PathBuf {
    let declared = luarc::runtime_version(project_root).map(|version| luarc::interpreters_for(&version)).unwrap_or_default();
    interpreter_on(std::env::var_os("PATH").as_deref(), &declared)
}

/// The first of `preferred`, then of [`INTERPRETERS`], found in `path`'s
/// directories.
pub(crate) fn interpreter_on(path: Option<&OsStr>, preferred: &[String]) -> PathBuf {
    let dirs: Vec<PathBuf> = path.map(|path| std::env::split_paths(path).collect()).unwrap_or_default();
    preferred
        .iter()
        .map(String::as_str)
        .chain(INTERPRETERS)
        .find_map(|name| {
            let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
            dirs.iter().map(|dir| dir.join(&file)).find(|candidate| candidate.is_file())
        })
        .unwrap_or_else(|| PathBuf::from(INTERPRETERS[0]))
}

/// The process that runs `run.entry_point`, a path to the file. Interpreter
/// options go before the script and program arguments after it, where Lua
/// puts them in `arg`.
pub(crate) fn command(project_root: &Path, run: &RunSpec) -> CommandSpec {
    let cwd = run.working_dir.clone().unwrap_or_else(|| project_root.to_path_buf());
    let mut spec = CommandSpec::new(interpreter(project_root), cwd)
        .args(["-e", UNBUFFERED_STDOUT])
        .args(run.vm_arguments())
        .arg(run.entry_point.clone())
        .args(run.program_arguments());
    for (key, value) in &run.env {
        spec = spec.env(key.clone(), value.clone());
    }
    spec
}

/// The error an interpreter prints when a script fails, loading or running:
/// `lua: /p/main.lua:3: attempt to call a nil value (local 'x')`. The program
/// is named as it was started, which is a full path here
/// (`/usr/bin/luajit: ...`, `C:\Program Files\Lua\lua.exe: ...`), so only its
/// file name is checked. The stack traceback lines after it name callers, not
/// the fault, so they are left as text.
///
/// busted prints a failed or broken test's error bare, under a line naming
/// the test: `spec/calc_spec.lua:6: Expected objects to be the same.`. Such a
/// line starts at the path (traceback lines start with a tab), and the path
/// holds no whitespace, which keeps out a sentence that merely quotes a
/// location (`hello from main.lua:3: ...`).
pub(crate) fn parse_error_line(line: &str) -> Option<BuildProblem> {
    if let Some((program, rest)) = line.split_once(": ") {
        let program_name = program.rsplit(['/', '\\']).next().unwrap_or(program);
        if program_name.starts_with("lua") && !program_name.contains(char::is_whitespace) {
            return located(rest, true);
        }
    }
    if line.starts_with(char::is_whitespace) {
        return None;
    }
    located(line, false)
}

/// `<path>.lua:<line>: <message>` at the start of `text`. The path may hold
/// ".lua:", and ": " or spaces when `after_program` (an interpreter's error,
/// whose prefix already says what the line is), so the split is at the first
/// `.lua:<digits>: ` rather than at the first colon.
pub(crate) fn located(text: &str, after_program: bool) -> Option<BuildProblem> {
    let mut search = 0;
    while let Some(found) = text[search..].find(".lua:") {
        let path_end = search + found + ".lua".len();
        if !after_program && text[..path_end].contains(char::is_whitespace) {
            return None;
        }
        let after = &text[path_end + 1..];
        let digits = after.chars().take_while(char::is_ascii_digit).count();
        if digits > 0
            && let Some(message) = after[digits..].strip_prefix(": ")
        {
            return Some(BuildProblem {
                path: PathBuf::from(&text[..path_end]),
                line: after[..digits].parse().ok()?,
                column: 1,
                severity: ProblemSeverity::Error,
                message: message.to_string(),
            });
        }
        search = path_end;
    }
    None
}

#[cfg(test)]
#[path = "run_test.rs"]
mod run_test;
