//! Provide a fresh one- or two-member Cargo workspace for each CLI case.

use std::fs;

use super::{INACTIVE, LIBRARY, Project};

#[rstest::fixture]
pub(crate) fn feature_workspace(workspace: Project) -> Project {
    workspace.write("provider/Cargo.toml", "[package]\nname='provider'\nversion='0.1.0'\nedition.workspace=true\n[features]\ndefault=[]\nfull=['export']\nexport=[]\n");
    workspace.write("Cargo.toml", "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.package]\nedition='2024'\n[workspace.dependencies.alias]\npackage='provider'\npath='provider'\n");
    workspace.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition.workspace=true\n[dependencies.alias]\nworkspace=true\n");

    workspace
}

#[rstest::fixture]
pub(crate) fn inactive_alias(workspace: Project) -> Project {
    workspace.write("demo/Cargo.toml", INACTIVE);
    workspace.write("demo/src/main.rs", "//! Binary\nfn main() {}\n");
    workspace.write(
        "tydi.toml",
        "lint.dependencies.binary_dependency_in_library.settings.packages=['provider']\n",
    );

    workspace
}

#[rstest::fixture]
pub(crate) fn project(#[default("")] source: &str) -> Project {
    Project::new(source)
}

#[rstest::fixture]
pub(crate) fn workspace(#[with(LIBRARY)] project: Project) -> Project {
    project.write("Cargo.toml", "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.package]\nedition='2024'\n[workspace.lints.rust]\nunsafe_code='deny'\n[workspace.dependencies]\nprovider={path='provider'}\n");
    fs::create_dir_all(project.0.path().join("provider/src")).unwrap();
    project.write("provider/src/lib.rs", "//! Provider\n");
    project.write(
        "provider/Cargo.toml",
        "[package]\nname='provider'\nversion='0.1.0'\nedition.workspace=true\n[features]\nexport=[]\n",
    );

    project
}
