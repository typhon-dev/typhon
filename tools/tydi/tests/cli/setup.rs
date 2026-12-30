//! Check fixture recommendations against authored setup, scope and explicit module edges.

use std::fs;

use super::ProjectFixture;
use super::workspaces::project;

const FILE: &str = "demo/src/lib.rs";
const INJECT: &str = "fixtures.redundant_construction";
const PARAMETERIZED: &str = "tests.unparameterized_setup";
const REPEATED: &str = "tests.repeated_setup";

#[rstest::rstest]
fn existing_provider_wins_over_a_group_suggestion(project: ProjectFixture) {
    let source = r#"#[rstest::fixture]
fn project(#[default("")] source: &str) -> Project { Project::new(source) }
#[test] fn a() { let p = Project::new("one"); }
#[rstest::rstest] fn b() { let p = Project::new("two"); }
#[test] fn c() { let p = Project::new("three"); }
#[rstest::fixture] fn workspace() -> Workspace { let p = Project::new("lib"); build(p) }
"#;

    project.write(FILE, source);

    let args = ["lint", "--rule", INJECT, "--rule", PARAMETERIZED, FILE];
    let report = project.json(&args, 0);
    let findings = report["findings"].as_array().unwrap();

    assert_eq!(findings.len(), 4, "{report}");
    assert!(findings.iter().all(|item| item["id"] == INJECT && item["severity"] == "warning"));
    assert_eq!(findings[0]["start"], source.find("let p").unwrap());
    assert!(findings[0]["message"].as_str().unwrap().contains("project"));
    assert!(findings[0]["help"].as_str().unwrap().contains("#[with("));
    assert_eq!(findings[0]["correction"], "manual");
    assert_eq!(report["edits"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(project.0.path().join(FILE)).unwrap(), source);

    project.run(&["lint", "--deny-warnings", "--rule", INJECT, FILE], 1);
    project.run(&["fmt", "--check", "--rule", INJECT, FILE], 2);
}

#[rstest::rstest]
fn imported_wrapper_requires_a_matching_constructor(project: ProjectFixture) {
    let provider = "use super::Project; #[rstest::fixture] pub(crate) fn project(s: &str) -> Project { Project::new(s) }";
    let consumer = "use super::Project; use super::providers::project as database; #[test] fn t() { let db = Project::new(\"test\"); }";
    let args = ["lint", "--rule", INJECT, "demo/src"];

    project.write(FILE, "mod cases; mod providers; struct Project;");
    project.write("demo/src/providers.rs", provider);
    project.write("demo/src/cases.rs", consumer);

    let report = project.json(&args, 0);

    assert_eq!(report["findings"][0]["path"], "demo/src/cases.rs");
    assert!(report["findings"][0]["message"].as_str().unwrap().contains("database"));

    for wrong in [
        consumer.replace("super::Project", "another::Project"),
        consumer.replace("use super::providers::project as database;", ""),
    ] {
        project.write("demo/src/cases.rs", &wrong);

        assert_eq!(project.json(&args, 0)["findings"], serde_json::json!([]));
    }
}

#[rstest::rstest]
#[case::different_inputs("let a=load(1);", "let b=load(2);", 1)]
#[case::renamed("let a=load(1);", "let b=load(1);", 1)]
#[case::same("let a=load(1);", "let a=load(1);", 0)]
#[case::different_calls("let a=load(1);", "let b=save(1);", 0)]
#[case::different_types("let a=load(1);", "let a=load(\"1\");", 0)]
#[case::data("let a=1;", "let b=2;", 0)]
#[case::not_setup("run();let a=load(1);", "run();let a=load(2);", 0)]
fn parameterized_prefixes_require_variation(
    project: ProjectFixture,
    #[case] a: &str,
    #[case] b: &str,
    #[case] count: usize,
) {
    let input =
        format!("#[test] fn a(){{{a}}} #[test] fn b(){{{b}}} #[rstest::rstest] fn c(){{{b}}}");

    project.write(FILE, &input);

    let report = project.json(&["lint", "--rule", PARAMETERIZED, FILE], 0);
    let findings = report["findings"].as_array().unwrap();

    assert_eq!(findings.len(), count, "{report}");
    assert!(
        findings.iter().all(|item| item["id"] == PARAMETERIZED && item["severity"] == "warning")
    );
}

#[rstest::rstest]
fn parameterized_tests_do_not_extract_actions_on_an_injected_value(project: ProjectFixture) {
    let text = r"
        #[rstest::rstest] fn a(project: Project) { let report = project.run(1); }
        #[rstest::rstest] fn b(project: Project) { let report = project.run(2); }
        #[rstest::rstest] fn c(project: Project) { let report = project.run(3); }
    ";

    project.write(FILE, text);

    let report = project.json(&["lint", "--rule", PARAMETERIZED, FILE], 0);

    assert_eq!(report["findings"], serde_json::json!([]));
}

#[rstest::rstest]
#[case::injected_chain(
    "#[rstest::rstest] fn run(mut parser: Parser) { let result = parser.parse().unwrap(); }"
)]
#[case::failure_assertion("#[test] fn run() { let err = validate().expect_err(\"must fail\"); }")]
#[case::callback("#[rstest::rstest] fn run(#[case] build: fn() -> Db) { let db = build(); }")]
fn parameterized_tests_skip_assertions_and_injected_actions(
    project: ProjectFixture,
    #[case] test: &str,
) {
    let source = ["first", "second", "third"]
        .map(|name| test.replace("fn run", &format!("fn {name}")))
        .join("\n");

    project.write(FILE, &source);

    let report = project.json(&["lint", "--rule", REPEATED, FILE], 0);

    assert_eq!(report["findings"], serde_json::json!([]));
}

#[rstest::rstest]
#[case::conditional("#[cfg(unix)] #[rstest::fixture] fn db(s: &str) -> Db { Db::new(s) }")]
#[case::extra_step("#[rstest::fixture] fn db(s: &str) -> Db { reset(); Db::new(s) }")]
#[case::transformed("#[rstest::fixture] fn db(s: &str) -> Db { Db::new(s.trim()) }")]
#[case::mismatched("#[rstest::fixture] fn db() -> Db { Db::new(\"other\") }")]
#[case::ambiguous(
    "#[rstest::fixture] fn db(s: &str)->Db { Db::new(s) } #[rstest::fixture] fn other(s: &str)->Db { Db::new(s) }"
)]
#[case::helper("fn db(s: &str) -> Db { Db::new(s) }")]
fn provider_matching_abstains_without_proof(project: ProjectFixture, #[case] provider: &str) {
    project.write(FILE, &format!("{provider} #[test] fn t() {{ let value=Db::new(\"a\"); }}"));

    assert_eq!(
        project.json(&["lint", "--rule", INJECT, FILE], 0)["findings"],
        serde_json::json!([])
    );
}

#[rstest::rstest]
#[case::computed("let item = Db::new(read());")]
#[case::dependent("let path = read(); let item = Db::new(path);")]
#[case::local_type("let item = Db::new(1); struct Db;")]
fn provider_matching_skips_local_dependencies(project: ProjectFixture, #[case] body: &str) {
    let source = format!(
        "#[rstest::fixture] fn db(input: u32) -> Db {{ Db::new(input) }} #[test] fn run() {{ {body} }}"
    );

    project.write(FILE, &source);

    let report = project.json(&["lint", "--rule", INJECT, FILE], 0);

    assert_eq!(report["findings"], serde_json::json!([]));
}

#[rstest::rstest]
fn related_modules_share_setup_but_targets_do_not(project: ProjectFixture) {
    let source = "use super::Project; #[test] fn t() { let project=Project::new(\"lib\"); }";
    let args = ["lint", "--rule", REPEATED, "demo/src"];

    project.write(FILE, "struct Project; mod a; mod b;");

    for file in ["demo/src/a.rs", "demo/src/b.rs", "demo/src/unrelated.rs"] {
        project.write(file, source);
    }

    assert_eq!(project.json(&args, 0)["findings"], serde_json::json!([]));

    project.write(FILE, "struct Project; mod a; mod b; #[rstest::rstest] fn c() { let project=Project::new(\"lib\"); }");

    let report = project.json(&args, 0);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["id"], REPEATED);
    assert!(report["findings"][0]["message"].as_str().unwrap().contains("3 tests"));
    assert_eq!(
        project.json(&["lint", "--rule", REPEATED, FILE], 0)["findings"],
        serde_json::json!([])
    );
}

#[rstest::rstest]
#[case::exact(REPEATED, "1")]
#[case::parameterized(PARAMETERIZED, "2")]
fn setup_thresholds_are_configurable(
    project: ProjectFixture,
    #[case] id: &str,
    #[case] argument: &str,
) {
    let name = id.split_once('.').unwrap().1;
    let args = ["lint", "--rule", id, FILE];

    project.write(
        FILE,
        &format!("#[test] fn a(){{let x=make(1);}} #[test] fn b(){{let x=make({argument});}}"),
    );

    assert_eq!(project.json(&args, 0)["findings"], serde_json::json!([]));

    project.write("tydi.toml", &format!("lint.tests.{name}.settings.minimum=2"));

    assert_eq!(project.json(&args, 0)["findings"][0]["id"], id);

    project.run(&["fmt", "--check", "--rule", id, FILE], 2);
    project.write("tydi.toml", &format!("lint.tests.{name}.settings.minimum=1"));
    project.run(&["config", "validate"], 2);
}
