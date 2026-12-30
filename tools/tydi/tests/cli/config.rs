//! Check root policy through the same commands and reports used by Typhon developers.

use super::ProjectFixture;
use super::workspaces::project;

fn assert_explanation(
    project: &ProjectFixture,
    command: &str,
    category: &str,
    name: &str,
    rule: &toml::Value,
) {
    let id = format!("{category}.{name}");
    let output = project.run(&["explain", &id], 0);

    for label in ["Command:", "Why:", "Example:", "Scope:", "Default severity:"] {
        assert!(output.contains(label), "{id} is missing {label}");
    }

    let (_, example) = output.split_once("Effective configuration:\n\n").unwrap();
    let table = toml::from_str::<toml::Table>(example).unwrap();

    assert_eq!(&table[command][category][name], rule, "{id}");

    project.write("tydi.toml", example);
    project.run(&["config", "validate"], 0);
}

#[rstest::rstest]
fn configuration_round_trip(project: ProjectFixture) {
    let defaults = project.run(&["config", "show"], 0);
    let parsed: toml::Table = toml::from_str(&defaults).unwrap();

    assert_eq!(parsed.len(), 2);
    assert!(parsed["fmt"]["spacing"].get("declaration_spacing").is_some());
    assert!(parsed["lint"]["spacing"].get("invalid_import_gap").is_some());
    assert!(parsed["lint"]["source"].get("invalid_syntax").is_none());
    assert_eq!(
        parsed["lint"]["file_lines"]["long_file"]["settings"]["minimum"].as_integer(),
        Some(501)
    );

    project.write("tydi.toml", "");

    assert_eq!(project.run(&["config", "show"], 0), defaults);

    project.write("tydi.toml", &defaults);

    assert_eq!(project.run(&["config", "show"], 0), defaults);

    project.write("tydi.toml", "[lint.source]\nmissing_module_docs.severity='warning'");

    let dotted = project.run(&["config", "show"], 0);

    project.write("tydi.toml", "[lint.source.missing_module_docs]\nseverity='warning'");

    assert_eq!(project.run(&["config", "show"], 0), dotted);

    let report = project.json(&["lint", "demo/src/lib.rs"], 0);

    assert_eq!(report["findings"][0]["severity"], "warning");

    project.json(&["lint", "--deny-warnings", "demo/src/lib.rs"], 1);
    project.run(&["config", "validate"], 0);
}

#[rstest::rstest]
fn dependency_settings_respect_explicit_activation(project: ProjectFixture) {
    for (control, enabled) in [("", true), ("enabled=true", true), ("enabled=false", false)] {
        project.write(
            "tydi.toml",
            &format!("[lint.dependencies.binary_dependency_in_library]\n{control}\nsettings.packages=['anyhow']"),
        );

        let shown = project.run(&["config", "show"], 0);
        let parsed = toml::from_str::<toml::Table>(&shown).unwrap();

        assert_eq!(
            parsed["lint"]["dependencies"]["binary_dependency_in_library"]["enabled"].as_bool(),
            Some(enabled)
        );
    }
}

#[rstest::rstest]
fn documented_defaults_match_the_builtin_policy(project: ProjectFixture) {
    let reference = include_str!("../../tydi.default.toml");
    let defaults = project.run(&["config", "show"], 0);

    // Loading overrides fills missing keys, so compare the raw tables for completeness first.
    assert_eq!(
        toml::from_str::<toml::Table>(reference).unwrap(),
        toml::from_str::<toml::Table>(&defaults).unwrap()
    );

    project.write("tydi.toml", reference);
    project.run(&["config", "validate"], 0);

    assert_eq!(project.run(&["config", "show"], 0), defaults);
}

#[rstest::rstest]
fn explanations_include_context_and_reloadable_effective_settings(project: ProjectFixture) {
    let policy =
        "[lint.file_lines]\nlong_file.settings.minimum=1200\noversized_file.settings.minimum=1500";

    project.write("tydi.toml", policy);

    let resolved = project.run(&["config", "show"], 0);
    let categories = toml::from_str::<toml::Table>(&resolved).unwrap();

    for (command, groups) in &categories {
        for (category, group) in groups.as_table().unwrap() {
            for (name, rule) in group.as_table().unwrap() {
                assert_explanation(&project, command, category, name, rule);
                project.write("tydi.toml", policy);
            }
        }
    }
}

#[rstest::rstest]
#[case::category_control("lint.source.enabled=true")]
#[case::legacy("source.rules.missing_module_docs.enabled=true")]
#[case::unknown_command("[check]")]
#[case::mandatory_parse("[lint.source.invalid_syntax]")]
#[case::unknown_rule("lint.source.bad.enabled=true")]
#[case::format_warning("fmt.spacing.declaration_spacing.severity='warning'")]
#[case::non_boolean("lint.source.missing_module_docs.enabled=1")]
#[case::unknown_severity("lint.source.missing_module_docs.severity='fatal'")]
#[case::missing_namespace("lint.file_lines.long_file.minimum=50")]
#[case::overlapping_thresholds("lint.file_lines.long_file.settings.minimum=1000")]
#[case::zero_limit("lint.file_lines.oversized_file.settings.minimum=0")]
#[case::duplicate_control(
    "lint.source.missing_module_docs.enabled=false\nlint.source.missing_module_docs.enabled=true"
)]
fn invalid_configuration_fails_closed(project: ProjectFixture, #[case] input: &str) {
    project.write("tydi.toml", input);
    project.run(&["config", "validate"], 2);

    let report = project.json(&["lint", "demo/src/lib.rs"], 2);

    assert!(report["errors"][0].as_str().unwrap().contains("tydi.toml"));
}

#[rstest::rstest]
#[case::lint_fix_false("lint.source.missing_module_docs.fix", "false")]
#[case::format_severity("fmt.spacing.module_groups.severity", "'error'")]
#[case::enable_fix("lint.source.missing_module_docs.fix", "true")]
#[case::unknown_setting("lint.source.missing_module_docs.settings.minimum", "3")]
#[case::zero_minimum("lint.file_lines.long_file.settings.minimum", "0")]
#[case::high_review_threshold("lint.file_lines.long_file.settings.minimum", "1000")]
#[case::low_error_threshold("lint.file_lines.oversized_file.settings.minimum", "500")]
fn invalid_controls_and_settings_point_to_the_authored_value(
    #[with("//! Demo\n")] project: ProjectFixture,
    #[case] key: &str,
    #[case] value: &str,
) {
    let prefix = format!("# π\r\n{key} = ");
    let range = prefix.len()..prefix.len() + value.len();

    project.write("tydi.toml", &format!("{prefix}{value} # policy\r\n"));

    let report = project.json(&["lint", "demo/src"], 2);
    let error = report["errors"][0].as_str().unwrap();

    assert!(error.contains(&format!("{key} at bytes {range:?}")), "{error}");
    assert_eq!(report["findings"], serde_json::json!([]));
}

#[rstest::rstest]
#[case::lint("fmt.spacing.invalid_import_gap", "lint.spacing.invalid_import_gap")]
#[case::format("lint.thought_groups.blank_before_return", "fmt.thought_groups.blank_before_return")]
fn misplaced_rule_suggests_its_command(
    project: ProjectFixture,
    #[case] input: &str,
    #[case] expected: &str,
) {
    project.write("tydi.toml", &format!("[{input}]\nenabled=false"));

    let report = project.json(&["lint", "demo/src"], 2);
    let error = report["errors"][0].as_str().unwrap();

    assert!(error.contains(input) && error.contains(expected), "{error}");
}

#[rstest::rstest]
fn parse_is_explainable_but_not_configurable(project: ProjectFixture) {
    let explanation = project.run(&["explain", "source.invalid_syntax"], 0);

    assert!(explanation.contains("mandatory"));
    assert!(!explanation.contains("Effective configuration:"));
}

#[rstest::rstest]
fn threshold_conflict_identifies_both_overrides(project: ProjectFixture) {
    let text = "[lint.file_lines.oversized_file.settings]\nminimum = 420\n[lint.file_lines.long_file.settings]\nminimum = 600\n";

    project.write("tydi.toml", text);

    let report = project.json(&["fmt", "--check", "demo/src"], 2);
    let error = report["errors"][0].as_str().unwrap();

    for (rule, value) in [("long_file", "600"), ("oversized_file", "420")] {
        let start = text.find(value).unwrap();
        let range = start..start + value.len();
        let key = format!("lint.file_lines.{rule}.settings.minimum");

        assert!(error.contains(&format!("{key} at bytes {range:?}")), "{error}");
    }
}
