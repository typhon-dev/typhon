//! Exercise policies on declared Cargo edges, including inactive dependency tables.

use std::{fs, process};

use super::workspaces::project;
use super::{INACTIVE, LIBRARY, Layout, ProjectFixture};

const CONSUMER: &str = "dependencies.workspace_features";
const DEFAULTS: &str = "dependencies.enabled_default_features";
const EXPLICIT: &str = "dependencies.forbidden_feature";
const FORBIDDEN: &str =
    "[lint.dependencies.forbidden_feature]\nsettings.forbidden=['provider/full']\n";

#[rstest::rstest]
fn declared_defaults_include_empty_but_not_absent_features(
    #[from(project)]
    #[with(LIBRARY, Layout::Features)]
    p: ProjectFixture,
) {
    let original = fs::read_to_string(p.0.path().join("Cargo.toml")).unwrap();
    let flags = ["lint", "--rule", DEFAULTS, "Cargo.toml"];
    let report = p.json(&flags, 1);
    let finding = &report["findings"][0];

    assert_eq!(finding["path"], "Cargo.toml");
    assert_eq!(finding["id"], DEFAULTS);
    assert_eq!(finding["start"], original.find("alias").unwrap());
    assert_eq!(report["applied"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(p.0.path().join("Cargo.toml")).unwrap(), original);

    p.write("Cargo.toml", &format!("{original}default-features=false\n"));
    p.run(&flags, 0);
    p.write("Cargo.toml", &format!("{original}default-features=true\n"));
    p.run(&flags, 1);
    p.write("tydi.toml", "lint.dependencies.enabled_default_features.severity='warning'");

    let warning = p.json(&flags, 0);

    assert_eq!(warning["findings"][0]["severity"], "warning");
    assert_eq!(warning["findings"][0]["start"], original.len() + "default-features=".len());

    p.write(
        "provider/Cargo.toml",
        "[package]\nname='provider'\nversion='0.1.0'\nedition.workspace=true\n",
    );

    let clean = p.json(&flags, 0);

    assert_eq!(clean["limitations"], serde_json::json!([]));
    assert!(!p.0.path().join("Cargo.lock").exists());
}

#[rstest::rstest]
fn direct_and_forwarded_features_use_package_identity(
    #[from(project)]
    #[with(LIBRARY, Layout::Features)]
    p: ProjectFixture,
) {
    let input = "demo/Cargo.toml";
    let text = "[package]\nname='demo'\nversion='0.1.0'\nedition.workspace=true\n[dependencies.alias]\nworkspace=true\noptional=true\nfeatures=['export','full','default']\n[features]\ndefault=['alias/export']\nextra=['alias?/full','alias/default','dep:alias']\n";
    let flags = ["lint", "--rule", EXPLICIT, input];

    p.write(input, text);

    let builtin = p.json(&flags, 1);

    assert_eq!(builtin["findings"].as_array().unwrap().len(), 2);

    p.write("tydi.toml", FORBIDDEN);
    p.write("tydi.toml", &p.run(&["config", "show"], 0));

    let report = p.json(&flags, 1);
    let findings = report["findings"].as_array().unwrap();

    assert_eq!(findings.len(), 4);

    for (finding, token) in
        findings.iter().zip(["'full'", "'default'", "'alias?/full'", "'alias/default'"])
    {
        let start = text.find(token).unwrap();

        assert_eq!(finding["id"], EXPLICIT);
        assert_eq!(finding["path"], input);
        assert_eq!(finding["start"], start);
        assert_eq!(finding["end"], start + token.len());
    }

    assert_eq!(report["edits"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(p.0.path().join(input)).unwrap(), text);

    p.write(
        input,
        &text.replace(",'full','default'", "").replace("'alias?/full','alias/default',", ""),
    );
    p.run(&flags, 0);
    p.run(&["fmt", "--check", "--rule", EXPLICIT, input], 2);
}

#[rstest::rstest]
fn explicit_member_manifest_never_expands_to_other_members_or_sources(
    #[from(project)]
    #[with(LIBRARY, Layout::Workspace)]
    p: ProjectFixture,
) {
    p.write("demo/src/lib.rs", "???");

    let report = p.json(&["lint", "demo/Cargo.toml"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["id"], "workspace.missing_lint_inheritance");
    assert_eq!(report["findings"][0]["path"], "demo/Cargo.toml");

    p.run(&["fmt", "--check", "demo/Cargo.toml"], 2);
}

#[rstest::rstest]
#[case::build("build-dependencies")]
#[case::dev("dev-dependencies")]
#[case::inactive("target.'cfg(target_os = \"none\")'.dependencies")]
fn feature_selections_cover_each_dependency_table(
    #[from(project)]
    #[with(LIBRARY, Layout::Workspace)]
    p: ProjectFixture,
    #[case] section: &str,
) {
    let text = format!(
        "[package]\nname='demo'\nversion='0.1.0'\nedition.workspace=true\n[{section}.renamed]\npackage='provider'\npath='../provider'\nfeatures=['full']\n"
    );

    p.write("demo/Cargo.toml", &text);
    p.write("tydi.toml", FORBIDDEN);
    p.run(&["lint", "--rule", EXPLICIT, "-p", "demo"], 1);
    p.write("tydi.toml", &FORBIDDEN.replace("provider/full", "renamed/full"));
    p.run(&["lint", "--rule", EXPLICIT, "-p", "demo"], 0);
}

#[rstest::rstest]
#[case::binary_only("dependencies.binary_dependency_in_library")]
#[case::centralized_version("dependencies.member_version")]
#[case::workspace_inheritance("dependencies.invalid_workspace_inheritance")]
fn inactive_renames_match_package_identity_and_original_key(
    #[from(project)]
    #[with(LIBRARY, Layout::InactiveAlias)]
    p: ProjectFixture,
    #[case] rule: &str,
) {
    let report = p.json(&["lint", "--rule", rule, "-p", "demo"], 1);
    let finding = &report["findings"][0];

    assert_eq!(finding["path"], "demo/Cargo.toml");
    assert_eq!(finding["id"], rule);
    assert_eq!(finding["start"], INACTIVE.find("alias").unwrap());
    assert_eq!(finding["end"], INACTIVE.find("alias").unwrap() + 5);
}

#[rstest::rstest]
fn invalid_project_data_cannot_activate_a_rule(
    #[from(project)]
    #[with(LIBRARY, Layout::Workspace)]
    p: ProjectFixture,
) {
    for text in [
        "lint.dependencies.forbidden_feature.settings.forbidden=['full']",
        "lint.dependencies.forbidden_feature.settings.forbidden=['/feature']",
        "lint.dependencies.forbidden_feature.settings.forbidden=['package/']",
        "lint.dependencies.forbidden_feature.settings.forbidden=['package/a/b']",
        "lint.dependencies.forbidden_feature.settings.forbidden=['alias?/full']",
        "lint.dependencies.workspace_features.settings.forbidden=[]",
        "lint.dependencies.tool_boundary_violation.settings.packages=['demo']\nlint.dependencies.tool_boundary_violation.settings.shared_leaves=['demo']",
        "lint.dependencies.tool_boundary_violation.settings.packages=['demo']\nlint.dependencies.tool_boundary_violation.settings.shared_leaves=['unknown']",
        "lint.source.missing_module_docs.settings.shared_leaves=['demo']",
        "lint.dependencies.direction.enabled=true",
        "lint.imports.stdlib_imports.enabled=false",
        "lint.imports.qualified_macros.enabled=false",
        "lint.features.optional_dependency_gate.enabled=true",
        "fmt.thought_groups.blank_after_multiline_let.enabled=true",
        "fmt.thought_groups.blank_before_multiline_let.enabled=true",
        "lint.dependencies.tool_boundary_violation.enabled=true",
        "lint.dependencies.tool_boundary_violation.settings.packages=['missing']",
        "lint.features.forwarding.settings.chains=[['demo/one']]",
        "lint.source.missing_module_docs.settings.packages=['demo']",
    ] {
        p.write("tydi.toml", text);
        p.run(&["config", "validate"], 2);
    }
}

#[rstest::rstest]
fn locked_registry_evidence_requires_an_inherited_edge(project: ProjectFixture) {
    let root = project.0.path();
    let lock = "version = 4\n[[package]]\nname='demo'\nversion='0.1.0'\ndependencies=['sample']\n[[package]]\nname='sample'\nversion='1.0.0'\nsource='registry+https://github.com/rust-lang/crates.io-index'\n";
    let member = "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n";
    let args = ["lint", "--rule", DEFAULTS, "Cargo.toml"];

    fs::create_dir_all(root.join(".cargo")).unwrap();
    fs::create_dir_all(root.join("vendor/sample/src")).unwrap();
    project.write(".cargo/config.toml", "[source.crates-io]\nreplace-with='local-fixture'\n[source.local-fixture]\ndirectory='vendor'\n");
    project.write("vendor/sample/.cargo-checksum.json", r#"{"files":{},"package":null}"#);
    project.write(
        "vendor/sample/Cargo.toml",
        "[package]\nname='sample'\nversion='1.0.0'\nedition='2024'\n[features]\ndefault=[]\n",
    );
    project.write("vendor/sample/src/lib.rs", "compile_error!(\"do not build\");");
    project.write("Cargo.lock", lock);
    project.write("Cargo.toml", "[workspace]\nmembers=['demo']\nresolver='3'\n[workspace.dependencies.some-lib]\npackage='sample'\nversion='1'\n");
    project.write("demo/Cargo.toml", &format!("{member}some-lib.workspace=true\n"));

    let inherited = project.json(&args, 1);

    assert_eq!(inherited["findings"][0]["id"], DEFAULTS);
    assert_eq!(inherited["limitations"], serde_json::json!([]));

    project
        .write("demo/Cargo.toml", &format!("{member}some-lib={{package='sample',version='1'}}\n"));

    let unrelated = project.json(&args, 0);

    assert_eq!(unrelated["limitations"].as_array().unwrap().len(), 1);
    assert_eq!(fs::read_to_string(root.join("Cargo.lock")).unwrap(), lock);
    assert!(!root.join("target").exists());
}

#[rstest::rstest]
fn root_features_are_scoped_and_reported_once(
    #[from(project)]
    #[with(LIBRARY, Layout::Features)]
    p: ProjectFixture,
) {
    let root = fs::read_to_string(p.0.path().join("Cargo.toml")).unwrap();
    let text = format!("{root}features=['export']\n")
        .replace("'demo','provider'", "'demo','other','provider'");

    fs::create_dir_all(p.0.path().join("other/src")).unwrap();
    p.write("other/src/lib.rs", "//! Other\n");
    p.write("other/Cargo.toml", "[package]\nname='other'\nversion='0.1.0'\nedition.workspace=true\n[target.'cfg(windows)'.build-dependencies]\nalias.workspace=true\n");
    p.write("Cargo.toml", &text);
    p.write("demo/src/lib.rs", "???");

    let report = p.json(&["lint", "Cargo.toml", "Cargo.toml"], 1);
    let findings = report["findings"].as_array().unwrap();

    assert_eq!(findings.len(), 2);
    assert_eq!(findings[1]["path"], "Cargo.toml");
    assert_eq!(findings[1]["id"], CONSUMER);
    assert_eq!(findings[1]["start"], text.find("features").unwrap());

    p.run(&["lint", "--rule", CONSUMER, "demo/Cargo.toml"], 0);
    p.run(&["lint", "--rule", CONSUMER, "-p", "demo"], 1);
    p.run(&["lint", "--rule", CONSUMER, "-p", "provider"], 0);

    let multiple =
        p.json(&["lint", "--rule", CONSUMER, "--rule", DEFAULTS, "-p", "demo", "-p", "other"], 1);

    assert_eq!(multiple["findings"], report["findings"]);

    p.run(&["lint", "--rule", CONSUMER, "-p", "other"], 1);
    p.run(&["lint", "--rule", CONSUMER], 1);
    p.run(&["fmt", "--check", "Cargo.toml"], 2);
    p.write("Cargo.toml", &format!("{root}features=[]\n"));
    p.run(&["lint", "--rule", CONSUMER, "Cargo.toml"], 0);
}

#[rstest::rstest]
fn shared_leaves_accept_inbound_edges_only(
    #[from(project)]
    #[with(LIBRARY, Layout::InactiveAlias)]
    p: ProjectFixture,
) {
    let id = "dependencies.tool_boundary_violation";
    let policy = "[lint.dependencies.tool_boundary_violation.settings]\npackages=['demo']\nshared_leaves=['provider']\n";

    p.write("tydi.toml", policy);
    p.run(&["lint", "--rule", id, "demo/Cargo.toml"], 0);
    p.write("tydi.toml", &p.run(&["config", "show"], 0));
    p.run(&["lint", "--rule", id, "demo/Cargo.toml"], 0);
    p.run(&["lint", "--rule", "dependencies.member_version", "demo/Cargo.toml"], 1);
    p.write(
        "tydi.toml",
        "[lint.dependencies.tool_boundary_violation.settings]\npackages=['provider']\nshared_leaves=['demo']",
    );
    p.run(&["lint", "--rule", id, "demo/Cargo.toml"], 1);
    p.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition.workspace=true\n[dev-dependencies]\nexternal='1'\n");
    p.run(&["lint", "--rule", id, "demo/Cargo.toml"], 1);
}

#[rstest::rstest]
fn tool_role_exempts_version_and_inheritance_only(
    #[from(project)]
    #[with(LIBRARY, Layout::InactiveAlias)]
    p: ProjectFixture,
) {
    p.write(
        "tydi.toml",
        "lint.dependencies.tool_boundary_violation.settings.packages=['provider']",
    );

    let report = p.json(
        &[
            "lint",
            "--rule",
            "dependencies.tool_boundary_violation",
            "--rule",
            "dependencies.invalid_workspace_inheritance",
            "--rule",
            "dependencies.member_version",
            "-p",
            "demo",
        ],
        1,
    );

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["id"], "dependencies.tool_boundary_violation");
    assert_eq!(fs::read_to_string(p.0.path().join("demo/Cargo.toml")).unwrap(), INACTIVE);
    assert!(!p.0.path().join("Cargo.lock").exists());
}

#[rstest::rstest]
fn unavailable_metadata_is_not_a_default_feature_violation(
    #[from(project)]
    #[with(LIBRARY, Layout::Features)]
    p: ProjectFixture,
) {
    let text = "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.package]\nedition='2024'\n[workspace.dependencies]\nalias='1'\n";

    p.write("Cargo.toml", text);

    let report = p.json(&["lint", "--rule", DEFAULTS, "Cargo.toml"], 0);

    assert_eq!(report["findings"], serde_json::json!([]));
    assert!(report["limitations"][0].as_str().unwrap().contains("alias"));
    assert!(!p.0.path().join("Cargo.lock").exists());

    let result = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
        .current_dir(p.0.path())
        .args(["lint", "--rule", DEFAULTS, "Cargo.toml"])
        .output()
        .unwrap();

    assert!(result.status.success());
    assert!(String::from_utf8(result.stderr).unwrap().contains("cannot confirm"));

    let other = p.json(&["lint", "--rule", CONSUMER, "Cargo.toml"], 0);

    assert_eq!(other["limitations"], serde_json::json!([]));
}

#[rstest::rstest]
fn workspace_names_and_inheritance_are_manifest_only(
    #[from(project)]
    #[with(LIBRARY, Layout::Workspace)]
    p: ProjectFixture,
) {
    let file = "demo/Cargo.toml";
    let manifest = "[package]\nname='utils'\nversion='0.1.0'\nedition='2024'\n";

    p.write(file, manifest);

    for id in ["workspace.generic_crate_name", "workspace.missing_lint_inheritance"] {
        let report = p.json(&["lint", "--rule", id, "-p", "utils"], 1);
        let finding = &report["findings"][0];

        assert_eq!(finding["id"], id);
        assert_eq!(finding["path"], file);
        assert_eq!(finding["severity"], "error");
        assert_eq!(finding["start"], manifest.find("'utils'").unwrap());
        assert_eq!(fs::read_to_string(p.0.path().join(file)).unwrap(), manifest);
    }

    p.write(file, "[package]\nname='demo-utils'\nversion='0.1.0'\nautotests=true\nedition.workspace=true\n[lints]\nworkspace=true\n[dependencies]\nprovider={workspace=true,features=['export']}\n");
    p.run(&["lint", "-p", "demo-utils"], 0);
}

#[rstest::rstest]
fn workspace_settings_and_reverse_tool_edges(
    #[from(project)]
    #[with(LIBRARY, Layout::InactiveAlias)]
    p: ProjectFixture,
) {
    let input = "demo/Cargo.toml";

    p.write(input, &INACTIVE.replace("[package]", "[package]\nautotests=false"));
    p.write("tydi.toml", "lint.dependencies.tool_boundary_violation.settings.packages=['demo']");

    for id in [
        "workspace.invalid_edition_policy",
        "workspace.disabled_test_autodiscovery",
        "dependencies.tool_boundary_violation",
    ] {
        let result = p.json(&["lint", "--rule", id, input], 1);

        assert_eq!(result["findings"][0]["id"], id);
        assert_eq!(result["findings"][0]["path"], input);
        assert_eq!(result["findings"][0]["severity"], "error");

        p.run(&["fmt", "--check", "--rule", id, input], 2);
    }
}
