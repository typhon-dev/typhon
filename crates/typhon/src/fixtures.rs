//! Temporary source trees for CLI input resolution.

use std::fs;

#[rstest::fixture]
pub(crate) fn temp_dir(#[default(&[])] files: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();

    for file in files {
        let path = dir.path().join(file);

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    dir
}
