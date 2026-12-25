//! `lua-language-server`: found on `PATH`, or installed in Settings > Language
//! Servers… from the server's own release for this platform.

use fg_extension::{ArchiveKind, InstallMethod, LanguageServerContribution, LatestVersionSource, ServerInstall};

use crate::LUA;

pub const LUA_LS: &str = "lua-language-server";
const LUA_LS_BINARY: &str = "lua-language-server";
const VERSION: &str = "3.19.4";

pub(crate) fn contribution() -> LanguageServerContribution {
    LanguageServerContribution {
        id: LUA_LS.to_string(),
        display_name: "Lua Language Server".to_string(),
        language_ids: vec![LUA.to_string()],
        binary_name: LUA_LS_BINARY.to_string(),
        args: Vec::new(),
        initialization_options: None,
        install: platform_asset().map(|(platform, kind, sha256)| install(platform, kind, sha256)),
        virtual_documents: None,
        host_runtime: None,
    }
}

/// The release for this platform: its name in the file's, how it is packed and
/// its SHA-256. `None` where there is none.
fn platform_asset() -> Option<(&'static str, ArchiveKind, &'static str)> {
    if cfg!(all(target_os = "linux", target_env = "gnu", target_arch = "x86_64")) {
        Some(("linux-x64", ArchiveKind::TarGz, "a43117ea088ff99c5b312e57c2d491d5fe4d31c9014550778d95aee1e356a558"))
    } else if cfg!(all(target_os = "linux", target_env = "gnu", target_arch = "aarch64")) {
        Some(("linux-arm64", ArchiveKind::TarGz, "daf2d6378fb77f33276918503e2bef365c68f5b53961e0a6a66ae22657340e6d"))
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some(("darwin-x64", ArchiveKind::TarGz, "3072a274b6b912a3b5c683d908f54d25be24b09df89a2f4eef39376766087bd4"))
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some(("darwin-arm64", ArchiveKind::TarGz, "989887857042ee424e0685f2c75cf0081e4e939a56ffcbac4b4a393988066993"))
    } else if cfg!(all(windows, target_arch = "x86_64")) {
        Some(("win32-x64", ArchiveKind::Zip, "2e4c5e5bf7c0efc88af194c16e5defe2bda684ed9c26bdcdfeb8408ca889e95c"))
    } else {
        None
    }
}

fn install(platform: &str, kind: ArchiveKind, sha256: &str) -> ServerInstall {
    let (extension, program) = match kind {
        ArchiveKind::Zip => ("zip", "lua-language-server.exe"),
        ArchiveKind::TarGz => ("tar.gz", "lua-language-server"),
    };
    let releases = "https://github.com/LuaLS/lua-language-server/releases/download";
    ServerInstall {
        version: VERSION.to_string(),
        method: InstallMethod::Archive {
            download_url: format!("{releases}/{VERSION}/lua-language-server-{VERSION}-{platform}.{extension}"),
            sha256: sha256.to_string(),
            kind,
            companions: Vec::new(),
        },
        launcher: vec!["bin".to_string(), program.to_string()],
        github_repo: "LuaLS/lua-language-server".to_string(),
        latest_version_source: LatestVersionSource::Releases,
        note: "Downloads the server's own release (about 4 MB), checked against a pinned checksum. It needs nothing \
               else to run."
            .to_string(),
    }
}

#[cfg(test)]
#[path = "server_test.rs"]
mod server_test;
