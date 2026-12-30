//! Verify routing, namespace evidence and scope isolation on small module graphs.

use std::{fs, process};

use super::ProjectFixture;
use super::workspaces::project;

#[rstest::rstest]
fn checks_import_groups_and_respects_anonymous_traits(#[from(project)] p: ProjectFixture) {
    p.rule(
        "imports.split_attributed_imports",
        "#[cfg(test)] use a::A; use c::C; #[cfg(test)] use a::B;",
        1,
    );
    p.rule(
        "imports.split_attributed_imports",
        "#[cfg(unix)] use a::A; #[cfg(windows)] use a::B;",
        0,
    );
    p.rule("imports.split_attributed_imports", "use a as _; use c::C; use b as _;", 0);
    p.rule(
        "imports.split_attributed_imports",
        "use a::Trait as _; use c::C; use b::Trait as _;",
        0,
    );
}

#[rstest::rstest]
fn dependency_markers_exclude_traits_and_aliases(#[from(project)] p: ProjectFixture) {
    let id = "imports.anonymous_dependency_import";

    p.rule(id, "use typhon_macros::unused_deps; unused_deps![a, b];", 0);
    p.rule(id, "#[cfg(test)] unused_deps![a, b,];", 0);
    p.rule(id, "use std::{fmt::Write as _, io::Write as _};", 0);
    p.rule(id, "use {a as _, x::Trait as _};", 1);
    p.rule(id, "use {a as First, b as Second};", 0);
    p.rule(id, "use ::first as _;", 1);
    p.rule(id, "use crate::Trait as _; use super::Other as _;", 0);
    p.rule(id, "use Trait as _; use local::{self as _, Other};", 0);
    p.rule(id, "mod local {} use local as _;", 0);
    p.rule(id, "use external::Trait as local; use local as _;", 0);
    p.rule(id, "pub use external as _;", 0);
}

#[rstest::rstest]
#[case::skipped(
    "#[rustfmt::skip]\nuse {\n    annotate_snippets as _, cargo_metadata as _, clap as _,\n    insta as _, proptest as _,\n};",
    "annotate_snippets as _"
)]
#[case::plain("use {first as _, second as _};", "first as _")]
#[case::guarded(
    "#[cfg(test)]\r\n#[rustfmt::skip]\r\nuse {first as _, /* keep */ second as _};",
    "first as _"
)]
#[case::single("use first as _;", "first as _")]
#[case::vertical("use {\n    first as _,\n    second as _,\n};", "first as _")]
fn dependency_markers_recommend_the_macro(#[case] group: &str, #[case] marker: &str) {
    let id = "imports.anonymous_dependency_import";
    let file = "demo/src/lib.rs";
    let source = format!("\u{feff}//! Imports\n{group}\n");
    let p = ProjectFixture::new(&source);
    let report = p.json(&["lint", file], 1);
    let finding = &report["findings"][0];
    let start = source.find(marker).unwrap();

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(finding["id"], id);
    assert_eq!(finding["start"], start);
    assert_eq!(finding["end"], start + marker.len());
    assert!(finding["help"].as_str().unwrap().contains("use typhon_macros::unused_deps;"));
    assert!(finding["help"].as_str().unwrap().contains("unused_deps!["));
    assert_eq!(finding["severity"], "error");
    assert_eq!(finding["correction"], "manual");
    assert_eq!(report["edits"], serde_json::json!([]));
    assert_eq!(p.json(&["fmt", file], 0)["applied"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(p.0.path().join(file)).unwrap(), source);

    p.run(&["fmt", "--check", "--rule", id, file], 2);
    p.write("tydi.toml", "lint.imports.anonymous_dependency_import.enabled = false");
    p.run(&["lint", file], 0);
}

#[rstest::rstest]
fn facade_globs_need_positive_evidence_in_the_selected_scope(
    #[from(project)]
    #[with("//! Root\npub mod api;")]
    p: ProjectFixture,
) {
    fs::create_dir(p.0.path().join("demo/src/api")).unwrap();
    p.write("demo/src/api.rs", "//! Facade\nmod leaf;\npub use leaf::*;\n");
    p.write("demo/src/api/leaf.rs", "pub struct Value;");

    let args = ["lint", "--rule", "modules.namespace_export_in_facade", "demo/src/api.rs"];

    p.run(&args, 0);
    p.write("demo/src/api/leaf.rs", "pub mod internal {}\npub struct Value;");

    let report = p.json(&args, 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["path"], "demo/src/api.rs");
    assert_eq!(report["findings"][0]["line"], 3);

    p.write("demo/src/api.rs", "mod leaf; pub use leaf::internal as namespace;");
    p.run(&args, 1);
    p.write("demo/src/api.rs", "mod leaf; pub use leaf::Value;");
    p.run(&args, 0);
    p.write("demo/src/api/leaf.rs", "#[cfg(windows)] pub mod internal {}");
    p.write("demo/src/api.rs", "mod leaf; #[cfg(unix)] pub use leaf::*;");
    p.run(&args, 0);
    p.write("demo/src/api.rs", "mod leaf; pub use leaf::{self as exposed, Value};");
    p.run(&args, 1);
    p.write("demo/src/api.rs", "#[path=\"other.rs\"] mod leaf; pub use leaf::*;");
    p.write("demo/src/other.rs", "pub mod internal {}");
    p.run(&args, 1);
    p.write("demo/src/other.rs", "#[path=\"api.rs\"] mod cycle; pub use cycle::*;");
    p.run(&args, 0);
}

#[rstest::rstest]
#[case::guarded("#[cfg(test)] use a::One;\n#[cfg(test)] use b::Two;")]
#[case::conditional("#[cfg(unix)] use a::One;\n#[cfg(unix)] use b::Two;")]
fn grouped_imports_are_lint_only(#[case] group: &str) {
    let id = "spacing.invalid_import_gap";
    let file = "demo/src/lib.rs";
    let source = format!("use c::Three;\n{group}\nuse d::Four;\n");
    let project = ProjectFixture::new(&source);
    let args = ["lint", "--rule", id, file];
    let report = project.json(&args, 1);
    let finding = &report["findings"][0];

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(finding["id"], id);
    assert_eq!(finding["line"], 2);
    assert_eq!(finding["severity"], "error");
    assert_eq!(finding["correction"], "manual");
    assert!(finding["help"].as_str().unwrap().contains("#[rustfmt::skip]"));
    assert!(finding["help"].as_str().unwrap().contains("use {"));
    assert_eq!(report["edits"], serde_json::json!([]));

    let output = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
        .current_dir(project.0.path())
        .args(args)
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert!(stderr.contains("help:"));
    assert!(stderr.contains("#[rustfmt::skip]"));
    assert!(stderr.contains("use {"));
    assert!(project.run(&["explain", id], 0).contains("Command: tydi lint"));
    assert_eq!(project.run(&["fmt", "--check", file], 0), "");
    assert_eq!(project.json(&["fmt", file], 0)["applied"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(project.0.path().join(file)).unwrap(), source);

    project.run(&["fmt", "--check", "--rule", id, file], 2);
    project.rule(id, &format!("{group}\n\nuse c::Three;\n"), 0);
    project.rule(id, "#[rustfmt::skip]\nuse {\n    a as _,\n    b as _,\n};\nuse c::Three;\n", 0);
    project.rule(id, "use a::Trait as _;\nuse b::Trait as _;\nuse c::Three;\n", 0);
}

#[rstest::rstest]
fn interrupted_markers_do_not_trigger_generic_grouping_help(
    #[with("//! Module\nuse a as _;\nuse b as _;\nuse c::Item;\nuse d as _;\n")]
    project: ProjectFixture,
) {
    let report = project.json(&["lint", "demo/src/lib.rs"], 1);
    let findings = report["findings"].as_array().unwrap();

    assert_eq!(findings.len(), 3);
    assert!(findings.iter().all(|finding| finding["id"] == "imports.anonymous_dependency_import"));
}

#[rstest::rstest]
#[case::function("fn run() {}")]
#[case::type_definition("pub struct Value;")]
#[case::constant("const LIMIT: u32 = 5;")]
#[case::implementation("impl Value {}")]
#[case::conditional("#[cfg(windows)] fn run() {}")]
#[case::macro_definition("#[macro_export] macro_rules! helper { () => {} }")]
#[case::unrelated_macro("generate_items!();")]
fn library_roots_and_facades_reject_implementation_items(
    #[from(project)] p: ProjectFixture,
    #[case] item: &str,
) {
    let id = "modules.implementation_in_facade";

    for (file, prefix) in [
        ("demo/src/lib.rs", ""),
        ("demo/src/lib.rs", "mod child;\n"),
        ("demo/src/api.rs", "mod child;\n"),
    ] {
        let source = format!("//! Routing\n{prefix}{item}\n");

        p.write(file, &source);

        let report = p.json(&["lint", "--rule", id, file], 1);
        let finding = &report["findings"][0];

        assert_eq!(report["findings"].as_array().unwrap().len(), 1);
        assert_eq!(finding["id"], id);
        assert_eq!(finding["severity"], "error");
        assert_eq!(finding["start"], source.find(item).unwrap());
        assert_eq!(finding["correction"], "manual");
        assert_eq!(fs::read_to_string(p.0.path().join(file)).unwrap(), source);
    }

    p.write("demo/src/leaf.rs", item);
    p.run(&["lint", "--rule", id, "demo/src/leaf.rs"], 0);
}

#[rstest::rstest]
fn roots_facades_and_inline_modules_have_distinct_policies(#[from(project)] p: ProjectFixture) {
    p.rule("modules.misordered_declarations", "mod z; mod a;", 1);
    p.rule("modules.misordered_declarations", "#[macro_use] mod z; mod a;", 0);
    p.rule("modules.implementation_in_facade", "mod implementation; struct Domain;", 1);
    p.rule(
        "modules.implementation_in_facade",
        "mod implementation; #[proc_macro] pub fn make() {}",
        0,
    );
    p.rule("modules.member_export_at_root", "mod child; pub use child::Thing;", 1);
    p.rule("modules.member_export_at_root", "pub mod child; use child::Thing;", 0);
    p.write("demo/src/main.rs", "mod child; pub use child::Thing; fn main() {}");
    p.run(&["lint", "--rule", "modules.implementation_in_facade", "demo/src/main.rs"], 0);
    p.run(&["lint", "--rule", "modules.member_export_at_root", "demo/src/main.rs"], 0);
    fs::create_dir(p.0.path().join("demo/src/outer")).unwrap();
    p.write("demo/src/outer.rs", "mod inner;");
    p.write("demo/src/outer/inner.rs", "mod nested { mod inline {} }");
    p.run(&["lint", "--rule", "modules.nested_facade", "demo/src"], 0);
    p.write("demo/src/outer/inner.rs", "mod nested;");
    p.run(&["lint", "--rule", "modules.nested_facade", "demo/src"], 1);
}

#[rstest::rstest]
fn routing_exempts_dependency_markers_and_proc_macro_entries(#[from(project)] p: ProjectFixture) {
    let id = "modules.implementation_in_facade";

    p.rule(id, "mod markers; use typhon_macros::unused_deps; unused_deps![first, second];", 0);
    p.rule(id, "#[proc_macro_derive(Model)] pub fn derive() {}", 0);
    p.rule(id, "#[proc_macro_attribute] pub fn attribute() {}", 0);
    p.write("demo/src/lib.rs", "//! Library\nfn implementation() {}\n");
    p.run(&["fmt", "--check", "--rule", id, "demo/src/lib.rs"], 2);
    p.write("tydi.toml", "lint.modules.implementation_in_facade.enabled=false");
    p.run(&["lint", "demo/src/lib.rs"], 0);
}

#[rstest::rstest]
#[case::negated("not(test)", 1)]
#[case::double_negative("not(not(test))", 0)]
#[case::compound_negative("all(unix, not(test))", 1)]
#[case::alternative("any(test, unix)", 1)]
#[case::required("any(all(test, unix), all(windows, test))", 0)]
#[case::negated_alternatives("not(any(not(test), windows))", 0)]
#[case::feature("feature = \"test\"", 1)]
#[case::unreachable("any()", 0)]
fn test_gate_respects_predicate_polarity(
    #[from(project)] p: ProjectFixture,
    #[case] predicate: &str,
    #[case] count: usize,
) {
    p.rule("modules.ungated_test_module", &format!("#[cfg({predicate})] mod tests;"), count);
}

#[rstest::rstest]
fn test_layout_distinguishes_production_and_integration_roots(#[from(project)] p: ProjectFixture) {
    let gate = "modules.ungated_test_module";

    p.rule(gate, "mod tests;", 1);
    p.rule(gate, "mod tests {}", 1);
    p.rule(gate, "#[cfg(unix)] mod tests;", 1);
    p.rule(gate, "#[cfg(all(unix, test))] mod tests;", 0);
    p.rule(gate, "#[cfg(test)] mod tests;", 0);
    p.rule(gate, "#[cfg(test)] mod inner { mod tests; }", 0);
    p.rule(gate, "#[cfg(test)] mod inner { #[cfg(not(test))] mod tests; }", 0);
    p.rule(gate, "#[cfg_attr(unix, cfg(test))] mod tests;", 0);
    fs::create_dir_all(p.0.path().join("demo/tests/fixtures")).unwrap();
    fs::create_dir_all(p.0.path().join("demo/src/tests")).unwrap();
    p.write("demo/tests/fixtures.rs", "mod helpers;");
    p.write("demo/tests/fixtures/support.rs", "mod helpers; fn f() {}");
    p.write("demo/tests/other.rs", "mod tests; fn f() {}");
    p.write("demo/src/tests.rs", "mod group;");
    p.write("demo/src/tests/group.rs", "mod nested;");

    for (id, path) in [
        ("modules.nested_test_module", "demo/src/tests/group.rs"),
        ("fixtures.unintended_test_target", "demo/tests/fixtures.rs"),
        ("modules.implementation_in_facade", "demo/tests/fixtures/support.rs"),
    ] {
        let result = p.json(&["lint", "--rule", id, path], 1);

        assert_eq!(result["findings"][0]["id"], id);
        assert_eq!(result["findings"][0]["path"], path);

        p.run(&["fmt", "--check", "--rule", id, path], 2);
    }

    p.run(&["lint", "--rule", gate, "demo/tests"], 0);
    p.run(
        &["lint", "--rule", "fixtures.unintended_test_target", "demo/tests/fixtures/support.rs"],
        0,
    );
    p.run(&["lint", "--rule", "modules.nested_test_module", "demo/src/tests.rs"], 0);
    p.run(&["lint", "--rule", "modules.implementation_in_facade", "demo/tests/other.rs"], 0);
}
