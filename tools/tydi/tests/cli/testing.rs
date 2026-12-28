//! Distinguish proven fixture violations from test refactoring advice.

use std::fmt::Write as _;
use std::fs;

use super::Project;
use super::workspaces::project;

fn advice(id: &str, source: &str, count: usize) {
    let p = Project::new(source);
    let args = ["lint", "--rule", id, "demo/src/lib.rs"];
    let report = p.json(&args, 0);
    let findings = report["findings"].as_array().unwrap();

    assert_eq!(findings.len(), count, "{report}");
    assert!(findings.iter().all(|f| f["severity"] == "warning" && f["id"] == id));

    if count != 0 {
        p.run(&["lint", "--deny-warnings", "--rule", id, "demo/src/lib.rs"], 1);
    }
}

#[test]
fn parameterization_needs_real_variation_or_a_named_assertion_loop() {
    let id = "tests.parameterized_cases";

    advice(id, "#[test] fn a(){run(1);} #[test] fn b(){run(1);} #[test] fn c(){run(2);}", 1);
    advice(id, "#[test] fn a(){run(1);} #[test] fn b(){run(1);} #[test] fn c(){run(1);}", 0);
    advice(id, "#[test] fn a(){run(1);} #[test] fn b(){run(2);} #[test] fn c(){run(\"2\");}", 0);
    advice(id, "#[test] fn t() { for _ in 0..10 { for a in inputs { assert!(a); } } }", 1);
    advice(id, "#[test] fn t() { for _ in 0..10 { assert!(ready()); } }", 0);
    advice(id, "#[test] fn t() { for a in inputs { consume(a); } }", 0);
}

#[test]
fn setup_reports_longest_prefix_per_distinct_sibling_set() {
    let id = "tests.repeated_setup";
    let mut tests = String::new();

    for name in ["a", "b", "c"] {
        write!(tests, "#[test] fn {name}() {{let x=load(1); let y=x.read();}}").unwrap();
    }

    advice(id, &tests, 1);
    tests.push_str("#[test] fn d(){let x=load(1);}");
    advice(id, &tests, 2);
    advice(
        id,
        "#[test] fn a(){let x=load(1);} #[test] fn b(){let x=load(2);} #[test] fn c(){let x=load(1);}",
        0,
    );
}

#[rstest::rstest]
fn attribute_aliases_cases_and_parameter_markers(#[from(project)] p: Project) {
    let id = "attributes.qualified_attributes";

    p.rule(
        "declarations.grouping",
        "use rstest::fixture as setup; #[setup] fn a() {} fn b() {}",
        1,
    );

    p.rule(id, "use rstest::fixture as data; #[data] fn input() {}", 1);
    p.rule(id, "use other::fixture; #[fixture] fn input() {}", 0);
    p.rule(id, "use rstest::rstest; #[cfg_attr(test, cfg_attr(unix, rstest))] fn example() {}", 1);
    p.rule(
        "attributes.case_description",
        "#[rstest::rstest] #[case(1)] #[case::named(2)] fn example(#[case] n:u8) {}",
        1,
    );
    p.rule("attributes.case_description", "#[other::rstest] #[case(1)] fn unrelated() {}", 0);
}

#[rstest::rstest]
fn calls_distinguish_injection_opaque_tokens_and_shadowing(#[from(project)] p: Project) {
    let id = "fixtures.direct_call";

    p.rule(id, "#[rstest::fixture] fn input() {} fn f() { fn input() {} input(); }", 0);
    p.rule(id, "#[rstest::fixture] fn input() {} fn f() { use other::input; input(); }", 0);
    p.rule(id, "#[rstest::fixture] fn input() {} fn f() { let input = input(); }", 1);

    p.rule(id,"#[rstest::fixture] fn input() {} fn f() { input(); assert!(input()); quote!(input()); log(\"input()\"); }",2);
    p.rule(id,"#[rstest::fixture] fn input() {} #[rstest::rstest] #[case::one(input())] fn f(#[case] value:u8) {}",1);
    p.rule(id,"#[rstest::fixture] fn input() {} fn f(input: fn()) { input(); } fn g(){ let input=other; input(); }",0);
    p.rule(
        id,
        "#[rstest::fixture] fn input() {} #[rstest::rstest] fn f(input: Input) { consume(input); }",
        0,
    );
    p.rule(id, "#[cfg(test)] #[rstest::fixture] fn input() {} fn f() {input();}", 0);
    advice(
        "fixtures.ambiguous_call",
        "#[cfg(test)] #[rstest::fixture] fn input() {} fn f() {input();}",
        1,
    );
    advice("fixtures.ambiguous_call", "#[rstest::fixture] fn input() {} fn f() {input();}", 0);
}

#[rstest::rstest]
fn fixture_aliases_cross_an_explicit_routing_file(
    #[from(project)]
    #[with("mod fixtures; use fixtures::db as database; fn f() { database(); }")]
    p: Project,
) {
    fs::create_dir(p.0.path().join("demo/src/fixtures")).unwrap();
    p.write("demo/src/fixtures.rs", "mod values; pub use values::pool as db;");
    p.write("demo/src/fixtures/values.rs", "#[rstest::fixture] pub fn pool() {} ");

    let report = p.json(&["lint", "--rule", "fixtures.direct_call", "demo/src/lib.rs"], 1);

    assert_eq!(report["findings"][0]["path"], "demo/src/lib.rs");

    p.run(&["lint", "--rule", "fixtures.location", "demo/src/fixtures/values.rs"], 0);
}

#[rstest::rstest]
fn fixture_scope_names_and_editorial_advice_are_separate(#[from(project)] p: Project) {
    advice("fixtures.terminology", "#[test] fn t() { let mock_service = create(); }", 1);
    advice("fixtures.terminology", "#[test] fn t() { external::mock_service(); }", 0);
    advice("fixtures.terminology", "/// Build a mock service.\n#[test] fn user() {}", 1);
    advice(
        "fixtures.ambiguous_call",
        "#[rstest::fixture] fn input() {} fn f() {let mut load=input; load=other; load();}",
        1,
    );
    p.rule("fixtures.location", "#[rstest::fixture] fn input() {}", 1);
    p.rule("fixtures.naming", "#[rstest::fixture] fn databaseFixture() {}", 1);
    p.rule(
        "fixtures.naming",
        "#[rstest::rstest] fn f(#[from(db)] fixture_db: Db, #[case] fixture_data: u8) {}",
        1,
    );
    p.rule("fixtures.naming", "struct Fixture; fn fixture_setup() {}", 0);
    advice("fixtures.terminology", "#[test] fn mock_service() { log(\"dummy\"); }", 1);
    advice("fixtures.terminology", "#[test] fn user() { log(\"mock service\"); }", 0);
}
