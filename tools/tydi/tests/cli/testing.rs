//! Distinguish proven fixture violations from test refactoring advice.

use std::fmt::Write as _;
use std::fs;

use super::ProjectFixture;
use super::workspaces::project;

fn advice(id: &str, source: &str, count: usize) {
    let p = ProjectFixture::new(source);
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
    let id = "tests.unparameterized_cases";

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
fn attribute_aliases_cases_and_parameter_markers(#[from(project)] p: ProjectFixture) {
    let id = "tests.unqualified_attribute";

    p.rule(
        "declarations.misgrouped_declarations",
        "use rstest::fixture as setup; #[setup] fn a() {} fn b() {}",
        1,
    );

    p.rule(id, "use rstest::fixture as data; #[data] fn input() {}", 1);
    p.rule(id, "use other::fixture; #[fixture] fn input() {}", 0);
    p.rule(id, "use rstest::rstest; #[cfg_attr(test, cfg_attr(unix, rstest))] fn example() {}", 1);
    p.rule(
        "tests.missing_case_description",
        "#[rstest::rstest] #[case(1)] #[case::named(2)] fn example(#[case] n:u8) {}",
        1,
    );
    p.rule("tests.missing_case_description", "#[other::rstest] #[case(1)] fn unrelated() {}", 0);
}

#[rstest::rstest]
fn calls_distinguish_injection_opaque_tokens_and_shadowing(#[from(project)] p: ProjectFixture) {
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
    p: ProjectFixture,
) {
    fs::create_dir(p.0.path().join("demo/src/fixtures")).unwrap();
    p.write("demo/src/fixtures.rs", "mod values; pub use values::pool as db;");
    p.write("demo/src/fixtures/values.rs", "#[rstest::fixture] pub fn pool() {} ");

    let report = p.json(&["lint", "--rule", "fixtures.direct_call", "demo/src/lib.rs"], 1);

    assert_eq!(report["findings"][0]["path"], "demo/src/lib.rs");

    p.run(&["lint", "--rule", "fixtures.misplaced_provider", "demo/src/fixtures/values.rs"], 0);
}

#[rstest::rstest]
fn fixture_scope_names_and_editorial_advice_are_separate(#[from(project)] p: ProjectFixture) {
    advice("tests.test_double_binding_name", "#[test] fn t() { let mock_service = create(); }", 1);
    advice("tests.test_double_binding_name", "#[test] fn t() { external::mock_service(); }", 0);
    advice("tests.test_double_documentation", "/// Build a mock service.\n#[test] fn user() {}", 1);
    advice(
        "fixtures.ambiguous_call",
        "#[rstest::fixture] fn input() {} fn f() {let mut load=input; load=other; load();}",
        1,
    );
    p.rule("fixtures.misplaced_provider", "#[rstest::fixture] fn input() {}", 1);
    p.rule("fixtures.redundant_fixture_term", "#[rstest::fixture] fn databaseFixture() {}", 1);
    p.rule(
        "fixtures.redundant_fixture_term",
        "#[rstest::rstest] fn f(#[from(db)] fixture_db: Db, #[case] fixture_data: u8) {}",
        1,
    );
    p.rule("fixtures.redundant_fixture_term", "struct Fixture; fn fixture_setup() {}", 0);
    advice("tests.test_double_function_name", "#[test] fn mock_service() { log(\"dummy\"); }", 1);
    advice("tests.test_double_function_name", "#[test] fn user() { log(\"mock service\"); }", 0);
}

#[rstest::rstest]
fn generic_case_descriptions_require_an_rstest_attribute(project: ProjectFixture) {
    let id = "tests.generic_case_description";

    project.rule(id, "#[other::rstest] #[case::valid(1)] fn t() {}", 0);
    project.rule(
        id,
        r##"
        #[rstest::rstest]
        // #[case::test(1)]
        #[case(1)] #[case::valid_input(2)] #[case::one_more(3)] #[case::test_1a(4)]
        fn t(#[case] input: u8) { log("#[case::invalid(1)]"); }
    "##,
        0,
    );
    project.rule(
        id,
        "use rstest::rstest as check;
        #[cfg_attr(test, check)]
        #[case::case(1)] #[case::example2(2)] #[case::fixture_3(3)]
        #[case::invalid(4)] #[case::ok(5)] #[case::one(6)]
        #[case::success(7)] #[case::test_12(8)] #[case::valid_(9)]
        fn t(#[case] input: u8) {}",
        9,
    );
}

#[rstest::rstest]
#[case::description("tests.generic_case_description", "valid_2")]
#[case::provider("fixtures.test_double_provider_name", "mock_user")]
#[case::binding("tests.test_double_binding_name", "fake_name")]
#[case::documentation("tests.test_double_documentation", "/// A test double.")]
#[case::function("tests.test_double_function_name", "dummy_input")]
fn test_policy_controls_are_independent(
    project: ProjectFixture,
    #[case] id: &str,
    #[case] span: &str,
) {
    let text = "//! π\n/// A test double.\n#[rstest::fixture] fn mock_user() {}\n\
                #[rstest::rstest] #[case :: valid_2(1)] fn dummy_input(#[case] fake_name: u8) {}";
    let path = "demo/src/lib.rs";
    let args = ["lint", "--rule", id, path];

    project.write(path, text);
    project.write("tydi.toml", &format!("lint.{id}.severity = 'error'"));

    let report = project.json(&args, 1);
    let findings = report["findings"].as_array().unwrap();
    let start = text.find(span).unwrap();

    assert_eq!(findings.len(), 1, "{report}");
    assert_eq!(findings[0]["id"], id);
    assert_eq!(findings[0]["severity"], "error");
    assert_eq!(findings[0]["start"], start);
    assert_eq!(findings[0]["end"], start + span.len());
    assert_eq!(fs::read_to_string(project.0.path().join(path)).unwrap(), text);

    project.write("tydi.toml", &format!("lint.{id}.enabled = false"));
    project.json(&args, 2);
}
