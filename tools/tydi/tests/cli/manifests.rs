//! Exercise policies on declared Cargo edges, including inactive dependency tables.

use std::fs;

use super::Project;

fn project() -> Project {
    let p = Project::new("//! Library\n");

    p.write("Cargo.toml", "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.lints.rust]\nunsafe_code='deny'\n[workspace.dependencies]\nprovider={path='provider'}\n");
    fs::create_dir_all(p.0.path().join("provider/src")).unwrap();
    p.write("provider/src/lib.rs", "//! Provider\n");
    p.write(
        "provider/Cargo.toml",
        "[package]\nname='provider'\nversion='0.1.0'\nedition='2024'\n[features]\nexport=[]\n",
    );

    p
}

#[test]
fn a_shortcut_cannot_replace_an_intermediate_feature_edge() {
    let p = project();

    fs::create_dir_all(p.0.path().join("middle/src")).unwrap();
    p.write("middle/src/lib.rs", "//! Intermediate\n");
    p.write("Cargo.toml", "[workspace]\nmembers=['demo','middle','provider']\nresolver='3'\n");
    p.write("middle/Cargo.toml", "[package]\nname='middle'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nprovider={path='../provider'}\n[features]\npass=['provider/export']\n");
    p.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nprovider={path='../provider'}\nmiddle={path='../middle'}\n[features]\nsend=['provider/export']\n");
    p.write("tydi.toml", "features.rules.forwarding.settings.chains=[['demo/send','middle/pass','provider/export']]\n");

    let report = p.json(&["lint", "--rule", "features.forwarding"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["path"], "demo/Cargo.toml");
    assert!(
        report["findings"][0]["message"].as_str().unwrap().contains("demo/send -> middle/pass")
    );
}

#[test]
fn configured_feature_edges_use_aliases_and_require_each_hop() {
    let p = project();
    let package = "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nlocal={package='provider',path='../provider',optional=true}\n[features]\n";

    p.write("tydi.toml", "features.rules.optional_dependency_gate.settings.packages=['provider']\nfeatures.rules.forwarding.settings.chains=[['demo/send','provider/export']]\n");
    p.write("demo/Cargo.toml", &format!("{package}send=['dep:local']\n"));

    for rule in ["features.optional_dependency_gate", "features.forwarding"] {
        p.run(&["lint", "--rule", rule, "-p", "demo"], 1);
    }

    p.write("demo/Cargo.toml", &format!("{package}local=['dep:local']\nsend=['local/export']\n"));
    p.run(
        &[
            "lint",
            "--rule",
            "features.forwarding",
            "--rule",
            "features.optional_dependency_gate",
            "-p",
            "demo",
        ],
        0,
    );
}

#[test]
fn explicit_member_manifest_never_expands_to_other_members_or_sources() {
    let p = project();

    p.write("demo/src/lib.rs", "???");

    let report = p.json(&["lint", "demo/Cargo.toml"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["id"], "workspace.workspace_lints");
    assert_eq!(report["findings"][0]["path"], "demo/Cargo.toml");

    p.run(&["fmt", "--check", "demo/Cargo.toml"], 2);
}

#[test]
fn inactive_renames_match_package_identity_and_original_key() {
    let p = project();
    let text = "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n[target.'cfg(windows)'.build-dependencies]\nalias={package='provider',path='../provider',version='0.1'}\n";

    p.write("demo/Cargo.toml", text);
    p.write("demo/src/main.rs", "//! Binary\nfn main() {}\n");
    p.write("tydi.toml", "dependencies.rules.binary_only.settings.packages=['provider']\ndependencies.rules.direction.settings.forbidden=[['demo','provider']]\n");

    for rule in [
        "dependencies.binary_only",
        "dependencies.direction",
        "dependencies.centralized_versions",
        "dependencies.inherit_workspace",
    ] {
        let report = p.json(&["lint", "--rule", rule, "-p", "demo"], 1);
        let finding = &report["findings"][0];

        assert_eq!(finding["path"], "demo/Cargo.toml");
        assert_eq!(finding["id"], rule);
        assert_eq!(finding["start"], text.find("alias").unwrap());
        assert_eq!(finding["end"], text.find("alias").unwrap() + 5);
    }

    p.write("tydi.toml", "dependencies.rules.tool_dependency.settings.packages=['provider']");

    let report = p.json(
        &[
            "lint",
            "--rule",
            "dependencies.tool_dependency",
            "--rule",
            "dependencies.inherit_workspace",
            "--rule",
            "dependencies.centralized_versions",
            "-p",
            "demo",
        ],
        1,
    );

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["id"], "dependencies.tool_dependency");
    assert_eq!(fs::read_to_string(p.0.path().join("demo/Cargo.toml")).unwrap(), text);
    assert!(!p.0.path().join("Cargo.lock").exists());
}

#[test]
fn invalid_project_data_cannot_activate_a_rule() {
    let p = project();

    for text in [
        "dependencies.rules.direction.enabled=true",
        "dependencies.rules.tool_dependency.settings.packages=['missing']",
        "features.rules.forwarding.settings.chains=[['demo/one']]",
        "source.rules.module_docs.settings.packages=['demo']",
    ] {
        p.write("tydi.toml", text);
        p.run(&["config", "validate"], 2);
    }
}

#[test]
fn workspace_names_and_inheritance_are_manifest_only() {
    let p = project();

    p.write("demo/Cargo.toml", "[package]\nname='utils'\nversion='0.1.0'\nedition='2024'\n");
    p.run(&["lint", "--rule", "workspace.crate_name", "-p", "utils"], 1);
    p.run(&["lint", "--rule", "workspace.workspace_lints", "-p", "utils"], 1);
    p.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n[lints]\nworkspace=true\n[dependencies]\nprovider={workspace=true,features=['export']}\n");
    p.run(&["lint", "-p", "demo"], 0);
}
