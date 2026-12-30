//! Verify provider contracts and the boundary between test helpers and production functions.

use std::{fs, process};

use super::ProjectFixture;
use super::workspaces::project;

#[rstest::rstest]
#[case::name(
    "fixtures.noncanonical_provider_name",
    "#[rstest::fixture] fn wrong() -> &mut Box<std::sync::Arc<AstNode>> { unreachable!() }",
    "wrong"
)]
#[case::duplicate(
    "fixtures.duplicate_provider",
    "use api::NodeId as Id; #[rstest::fixture] fn node_id() -> Id { unreachable!() } #[rstest::fixture] fn other() -> api::NodeId { unreachable!() }",
    "other"
)]
#[case::suffix(
    "fixtures.missing_struct_suffix",
    "struct Input; #[rstest::fixture] fn input() -> Input { Input }",
    "Input"
)]
#[case::collection(
    "fixtures.unnamed_return_type",
    "#[rstest::fixture] fn rows() -> Vec<u8> { vec![] }",
    "Vec<u8>"
)]
#[case::helper("tests.standalone_helper", "#[test] fn runs() { fn loose() {} }", "loose")]
fn contract_diagnostics(
    project: ProjectFixture,
    #[case] id: &str,
    #[case] body: &str,
    #[case] marker: &str,
) {
    let path = "demo/src/fixtures.rs";
    let source = format!("\u{feff}//! π\r\n{body}\r\n");
    let args = ["lint", "--rule", id, path];
    let start = source.find(marker).unwrap();

    project.write(path, &source);

    let report = project.json(&args, 1);
    let findings = report["findings"].as_array().unwrap();

    assert_eq!(findings.len(), 1, "{report}");
    assert_eq!(findings[0]["id"], id);
    assert_eq!(findings[0]["severity"], "error");
    assert_eq!(findings[0]["start"], start);
    assert_eq!(findings[0]["end"], start + marker.len());
    assert_eq!(report["edits"], serde_json::json!([]));

    project.write("tydi.toml", &format!("lint.{id}.severity='warning'\n"));

    assert_eq!(project.json(&args, 0)["findings"][0]["severity"], "warning");
    assert_eq!(fs::read_to_string(project.0.path().join(path)).unwrap(), source);
}

#[rstest::rstest]
#[case::wrappers(
    "fixtures.noncanonical_provider_name",
    "use std::sync::{Arc as Shared, RwLock}; #[rstest::fixture] fn ast_node() -> Shared<RwLock<Box<AstNodeFixture>>> { unreachable!() }",
    0
)]
#[case::borrow(
    "fixtures.noncanonical_provider_name",
    "#[rstest::fixture] fn node_id() -> &std::rc::Rc<std::cell::RefCell<NodeId>> { unreachable!() }",
    0
)]
#[case::conditional(
    "fixtures.noncanonical_provider_name",
    "#[cfg(a)] use a::Foo as Input; #[cfg(b)] use b::Bar as Input; #[rstest::fixture] fn foo() -> Input { unreachable!() }",
    0
)]
#[case::distinct(
    "fixtures.duplicate_provider",
    "#[rstest::fixture] fn a() -> left::Node { unreachable!() } #[rstest::fixture] fn b() -> right::Node { unreachable!() }",
    0
)]
#[case::production(
    "fixtures.missing_struct_suffix",
    "struct Node; #[rstest::fixture] fn node() -> Node { Node }",
    0
)]
#[case::collection_alias(
    "fixtures.unnamed_return_type",
    "type Rows = Vec<u8>; #[rstest::fixture] fn rows() -> Rows { vec![] }",
    1
)]
#[case::production_type_in_unit_test(
    "fixtures.missing_struct_suffix",
    "struct Node; #[cfg(test)] #[rstest::fixture] fn node() -> Node { Node }",
    0
)]
#[case::tuple(
    "fixtures.unnamed_return_type",
    "#[rstest::fixture] fn pair() -> (Node, Node) { unreachable!() }",
    1
)]
#[case::nominal(
    "fixtures.unnamed_return_type",
    "struct RowsFixture(Vec<u8>); #[rstest::fixture] fn rows() -> RowsFixture { unreachable!() }",
    0
)]
#[case::conditional_test(
    "tests.standalone_helper",
    "#[cfg(test)] mod checks { #[cfg_attr(test, test)] fn run() {} }",
    0
)]
#[case::ordinary(
    "tests.standalone_helper",
    "fn production() {} #[cfg(test)] mod checks { struct A; impl A { fn new() -> Self { A } } #[test] fn test_it() { let run = || A::new(); } }",
    0
)]
#[case::conjunctive_guard(
    "tests.standalone_helper",
    "#[cfg(all(test, unix))] mod checks { fn setup() {} }",
    1
)]
#[case::not_exclusive(
    "tests.standalone_helper",
    "#[cfg(any(test, unix))] fn also_production() {}",
    0
)]
#[case::guarded_provider(
    "fixtures.duplicate_provider",
    "#[cfg(test)] mod checks { #[rstest::fixture] fn node() -> Node { unreachable!() } #[rstest::fixture] fn second() -> Node { unreachable!() } }",
    1
)]
#[case::same_leaf_in_local_modules(
    "fixtures.duplicate_provider",
    "mod a { struct Node; #[rstest::fixture] fn node() -> Node { Node } } mod b { struct Node; #[rstest::fixture] fn node() -> Node { Node } }",
    0
)]
#[case::same_leaf_in_distinct_crates(
    "fixtures.duplicate_provider",
    "use other::Input as Alternate; #[rstest::fixture] fn first() -> Alternate { unreachable!() } #[rstest::fixture] fn second() -> Input { unreachable!() }",
    0
)]
#[case::generic_argument(
    "fixtures.duplicate_provider",
    "#[rstest::fixture] fn a() -> api::Client<Alpha> { unreachable!() } #[rstest::fixture] fn b() -> api::Client<Beta> { unreachable!() }",
    0
)]
#[case::shadowed_wrapper(
    "fixtures.noncanonical_provider_name",
    "struct Arc<T>(T); #[rstest::fixture] fn arc() -> Arc<Node> { unreachable!() }",
    0
)]
#[case::alias_cycle(
    "fixtures.noncanonical_provider_name",
    "type A = B; type B = A; #[rstest::fixture] fn name() -> A { unreachable!() }",
    0
)]
#[case::inline("tests.standalone_helper", "#[cfg(test)] mod checks { fn setup() {} }", 1)]
#[case::nested("tests.standalone_helper", "#[rstest::rstest] fn test_it() { fn setup() {} }", 1)]
fn contract_scope(
    project: ProjectFixture,
    #[case] id: &str,
    #[case] source: &str,
    #[case] count: usize,
) {
    project.rule(id, source, count);
}

#[rstest::rstest]
fn duplicate_detection_is_scoped_and_deterministic(project: ProjectFixture) {
    let root = project.0.path();
    let source =
        "use external::AstNode; #[rstest::fixture] fn ast_node() -> AstNode { unreachable!() }";

    fs::create_dir_all(root.join("demo/tests/fixtures")).unwrap();
    project.write("demo/src/fixtures.rs", source);
    project.write("demo/tests/fixtures/a.rs", source);
    project.write(
        "demo/tests/fixtures/b.rs",
        "#[rstest::fixture] fn second() -> std::sync::Arc<external::AstNode> { unreachable!() }",
    );

    let run = |workers: &str| {
        process::Command::new(env!("CARGO_BIN_EXE_tydi"))
            .current_dir(root)
            .env("RAYON_NUM_THREADS", workers)
            .args([
                "lint",
                "--rule",
                "fixtures.duplicate_provider",
                "-m",
                "json",
                "demo/src",
                "demo/tests",
            ])
            .output()
            .unwrap()
    };
    let single = run("1");
    let parallel = run("4");

    assert_eq!(single.status.code(), Some(1));
    assert_eq!(parallel.status.code(), Some(1));
    assert_eq!(single.stdout, parallel.stdout);

    let report: serde_json::Value = serde_json::from_slice(&single.stdout).unwrap();

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["path"], "demo/tests/fixtures/b.rs");
}

#[rstest::rstest]
#[case::generic_arguments(
    "use alpha::Config; #[rstest::fixture] fn client() -> api::Client<Config> { unreachable!() }",
    "use beta::Config; #[rstest::fixture] fn client() -> api::Client<Config> { unreachable!() }"
)]
#[case::crate_relative(
    "#[rstest::fixture] fn input() -> crate::model::Input { unreachable!() }",
    "#[rstest::fixture] fn input() -> crate::model::Input { unreachable!() }"
)]
fn independent_integration_types(project: ProjectFixture, #[case] left: &str, #[case] right: &str) {
    fs::create_dir_all(project.0.path().join("demo/tests")).unwrap();
    project.write("demo/tests/one.rs", left);
    project.write("demo/tests/two.rs", right);
    project.run(&["lint", "--rule", "fixtures.duplicate_provider", "demo/tests"], 0);
}

#[rstest::rstest]
#[case::guarded("#[cfg(test)] mod checks;", 1)]
#[case::shared("#[cfg(test)] mod checks; #[path = \"checks.rs\"] mod normal;", 0)]
#[case::production("mod checks;", 0)]
fn out_of_line_helpers(project: ProjectFixture, #[case] root: &str, #[case] code: i32) {
    project.write("demo/src/lib.rs", root);
    project.write("demo/src/checks.rs", "fn prepare() {} ");
    project.run(&["lint", "--rule", "tests.standalone_helper", "demo/src"], code);
}
