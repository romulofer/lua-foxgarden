//! StyLua, for the projects that are set up for it.

use std::path::{Path, PathBuf};

use fg_extension::CommandSpec;

const CONFIG_FILES: [&str; 2] = ["stylua.toml", ".stylua.toml"];

/// What formats `file`, given its text on the standard input. `None` in a
/// project that does not use StyLua, `Err` where it is not on this machine.
pub(crate) fn formatter(project_root: &Path, file: &Path) -> Option<Result<CommandSpec, String>> {
    let mut folders: Vec<PathBuf> = std::env::var_os("PATH").map(|path| std::env::split_paths(&path).collect()).unwrap_or_default();
    // Where `cargo install` puts it, which a desktop's `PATH` may leave out.
    folders.extend(std::env::home_dir().map(|home| home.join(".cargo/bin")));
    formatter_in(project_root, file, &folders)
}

fn formatter_in(project_root: &Path, file: &Path, folders: &[PathBuf]) -> Option<Result<CommandSpec, String>> {
    let mut above = file.ancestors().skip(1).take_while(|folder| folder.starts_with(project_root));
    above.find(|folder| CONFIG_FILES.iter().any(|name| folder.join(name).is_file()))?;
    let name = format!("stylua{}", std::env::consts::EXE_SUFFIX);
    let Some(program) = folders.iter().map(|folder| folder.join(&name)).find(|program| program.is_file()) else {
        return Some(Err("the project is formatted by StyLua, which is not on the PATH".to_string()));
    };
    let command = CommandSpec::new(program, project_root);
    Some(Ok(command.args(["--search-parent-directories", "--respect-ignores", "--stdin-filepath"]).args([file.display().to_string(), "-".to_string()])))
}

#[cfg(test)]
#[path = "stylua_test.rs"]
mod stylua_test;
