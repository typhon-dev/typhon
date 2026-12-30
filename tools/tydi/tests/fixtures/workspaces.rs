//! Provide a fresh one- or two-member Cargo workspace for each CLI case.

use std::fs;

use super::{INACTIVE, Layout, ProjectFixture};

#[rstest::fixture]
pub(crate) fn project(
    #[default("")] source: &str,
    #[default(Layout::Demo)] layout: Layout,
) -> ProjectFixture {
    let project = ProjectFixture::new(source);

    if matches!(layout, Layout::Demo) {
        return project;
    }

    project.write("Cargo.toml", "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.package]\nedition='2024'\n[workspace.lints.rust]\nunsafe_code='deny'\n[workspace.dependencies]\nprovider={path='provider'}\n");
    fs::create_dir_all(project.0.path().join("provider/src")).unwrap();
    project.write("provider/src/lib.rs", "//! Provider\n");
    project.write(
        "provider/Cargo.toml",
        "[package]\nname='provider'\nversion='0.1.0'\nedition.workspace=true\n[features]\nexport=[]\n",
    );

    match layout {
        Layout::Demo | Layout::Workspace => {}
        Layout::Features => {
            project.write("provider/Cargo.toml", "[package]\nname='provider'\nversion='0.1.0'\nedition.workspace=true\n[features]\ndefault=[]\nfull=['export']\nexport=[]\n");
            project.write("Cargo.toml", "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.package]\nedition='2024'\n[workspace.dependencies.alias]\npackage='provider'\npath='provider'\n");
            project.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition.workspace=true\n[dependencies.alias]\nworkspace=true\n");
        }
        Layout::InactiveAlias => {
            project.write("demo/Cargo.toml", INACTIVE);
            project.write("demo/src/main.rs", "//! Binary\nfn main() {}\n");
            project.write(
                "tydi.toml",
                "lint.dependencies.binary_dependency_in_library.settings.packages=['provider']\n",
            );
        }
    }

    project
}
