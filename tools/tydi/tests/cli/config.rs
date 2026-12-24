//! Check root policy through the same commands and reports used by Typhon developers.

use super::Project;

#[test]
fn configuration_round_trip() {
    let project = Project::new("");
    let defaults = project.run(&["config", "show"], 0);
    let parsed: toml::Table = toml::from_str(&defaults).unwrap();

    assert_eq!(
        parsed["file_lines"]["rules"]["cohesion"]["settings"]["minimum"].as_integer(),
        Some(501)
    );

    project.write("tydi.toml", "");

    assert_eq!(project.run(&["config", "show"], 0), defaults);

    project.write("tydi.toml", &defaults);

    assert_eq!(project.run(&["config", "show"], 0), defaults);

    project.write("tydi.toml", "[source.rules]\nmodule_docs.severity='warning'");

    let dotted = project.run(&["config", "show"], 0);

    project.write("tydi.toml", "[source.rules.module_docs]\nseverity='warning'");

    assert_eq!(project.run(&["config", "show"], 0), dotted);

    let report = project.json(&["lint", "demo/src/lib.rs"], 0);

    assert_eq!(report["findings"][0]["severity"], "warning");

    project.json(&["lint", "--deny-warnings", "demo/src/lib.rs"], 1);
    project.run(&["config", "validate"], 0);
}

#[test]
fn explanations_include_context_and_reloadable_effective_settings() {
    let project = Project::new("");

    let policy =
        "[file_lines.rules]\ncohesion.settings.minimum=1200\nexcessive.settings.minimum=1500";

    project.write("tydi.toml", policy);

    let resolved = project.run(&["config", "show"], 0);
    let categories = toml::from_str::<toml::Table>(&resolved).unwrap();

    for (category, group) in &categories {
        for name in group["rules"].as_table().unwrap().keys() {
            let id = format!("{category}.{name}");
            let output = project.run(&["explain", &id], 0);

            for label in ["Command:", "Why:", "Example:", "Scope:", "Default severity:"] {
                assert!(output.contains(label), "{id} is missing {label}");
            }

            let (_, example) = output.split_once("Effective configuration:\n\n").unwrap();
            let table = toml::from_str::<toml::Table>(example).unwrap();

            assert_eq!(table[category]["rules"][name], group["rules"][name]);

            project.write("tydi.toml", example);
            project.run(&["config", "validate"], 0);
            project.write("tydi.toml", policy);
        }
    }
}

#[test]
fn invalid_configuration_fails_closed() {
    let project = Project::new("");

    for input in [
        "source.enabled=true",
        "source.rules.bad.enabled=true",
        "source.rules.module_docs.fix=true",
        "source.rules.module_docs.enabled=1",
        "source.rules.module_docs.severity='fatal'",
        "file_lines.rules.cohesion.minimum=50",
        "file_lines.rules.cohesion.settings.minimum=1000",
        "file_lines.rules.excessive.settings.minimum=0",
        "source.rules.module_docs.enabled=false\nsource.rules.module_docs.enabled=true",
    ] {
        project.write("tydi.toml", input);
        project.run(&["config", "validate"], 2);

        let report = project.json(&["lint", "demo/src/lib.rs"], 2);

        assert!(report["errors"][0].as_str().unwrap().contains("tydi.toml"));
    }
}

#[test]
fn invalid_controls_and_settings_point_to_the_authored_value() {
    let project = Project::new("//! Demo\n");

    for (key, value) in [
        ("source.rules.parse.enabled", "false"),
        ("source.rules.parse.severity", "'warning'"),
        ("source.rules.module_docs.fix", "true"),
        ("source.rules.module_docs.settings.minimum", "3"),
        ("file_lines.rules.cohesion.settings.minimum", "0"),
        ("file_lines.rules.cohesion.settings.minimum", "1000"),
        ("file_lines.rules.excessive.settings.minimum", "500"),
    ] {
        let prefix = format!("# π\r\n{key} = ");
        let range = prefix.len()..prefix.len() + value.len();

        project.write("tydi.toml", &format!("{prefix}{value} # policy\r\n"));

        let report = project.json(&["lint", "demo/src"], 2);
        let error = report["errors"][0].as_str().unwrap();

        assert!(error.contains(&format!("{key} at bytes {range:?}")), "{error}");
        assert_eq!(report["findings"], serde_json::json!([]));
    }
}

#[test]
fn threshold_conflict_identifies_both_overrides() {
    let project = Project::new("");
    let text = "[file_lines.rules.excessive.settings]\nminimum = 420\n[file_lines.rules.cohesion.settings]\nminimum = 600\n";

    project.write("tydi.toml", text);

    let report = project.json(&["fmt", "--check", "demo/src"], 2);
    let error = report["errors"][0].as_str().unwrap();

    for (rule, value) in [("cohesion", "600"), ("excessive", "420")] {
        let start = text.find(value).unwrap();
        let range = start..start + value.len();
        let key = format!("file_lines.rules.{rule}.settings.minimum");

        assert!(error.contains(&format!("{key} at bytes {range:?}")), "{error}");
    }
}
