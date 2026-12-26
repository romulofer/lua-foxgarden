use super::*;

#[test]
fn only_a_project_set_up_for_it_is_formatted_by_stylua() {
    let dir = tempfile::tempdir().unwrap();
    let bin = tempfile::tempdir().unwrap();
    let folders = [bin.path().to_path_buf()];
    let file = dir.path().join("src/a.lua");
    assert_eq!(formatter_in(dir.path(), &file, &folders), None);
    std::fs::write(dir.path().join(".stylua.toml"), "").unwrap();
    assert!(formatter_in(dir.path(), &file, &folders).unwrap().is_err());
    let program = bin.path().join(format!("stylua{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&program, "").unwrap();
    let command = formatter_in(dir.path(), &file, &folders).unwrap().unwrap();
    assert_eq!(command.program, program);
    assert_eq!(command.args.last().unwrap(), "-");
}
