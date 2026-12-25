use super::*;

#[test]
fn the_download_is_named_the_way_the_releases_name_it() {
    let tar = install("linux-x64", ArchiveKind::TarGz, "ab");
    let InstallMethod::Archive { download_url, .. } = tar.method else { panic!("a download") };
    assert_eq!(
        download_url,
        "https://github.com/LuaLS/lua-language-server/releases/download/3.19.4/lua-language-server-3.19.4-linux-x64.tar.gz"
    );
    assert_eq!(tar.launcher, ["bin", "lua-language-server"]);

    let zip = install("win32-x64", ArchiveKind::Zip, "ab");
    let InstallMethod::Archive { download_url, .. } = zip.method else { panic!("a download") };
    assert!(download_url.ends_with("-win32-x64.zip"), "{download_url}");
    assert_eq!(zip.launcher, ["bin", "lua-language-server.exe"]);
}
