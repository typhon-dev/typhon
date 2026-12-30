//! Exercise validated spacing and per-file replacement in disposable workspaces.

use std::fs;

use super::ProjectFixture;
use super::workspaces::project;

const FILE: &str = "demo/src/lib.rs";
const ORIGINAL: &str = "//! π\nfn alpha() {}\nfn beta() {}\n";

#[test]
fn grouped_marker_guard_is_unchanged_next_to_formatted_declarations() {
    let imports = "use std::io;\n\nuse library::Parser;\n\n#[rustfmt::skip]\nuse {\n    insta as _,\n    rstest as _,\n};\n\n";
    let project = ProjectFixture::new(&format!("{imports}fn a() {{}}\nfn b() {{}}\n"));
    let report = project.json(&["fmt", FILE], 0);

    assert_eq!(report["applied"], serde_json::json!([FILE]));
    assert_eq!(
        fs::read_to_string(project.0.path().join(FILE)).unwrap(),
        format!("{imports}fn a() {{}}\n\nfn b() {{}}\n")
    );

    project.run(&["fmt", "--check", FILE], 0);
}

#[cfg(unix)]
#[test]
fn replacement_preserves_mode_and_refuses_links() {
    use std::os::unix;
    use std::os::unix::fs::PermissionsExt as _;

    let project = ProjectFixture::new(ORIGINAL);
    let file = project.0.path().join(FILE);
    let link = project.0.path().join("demo/src/link.rs");

    unix::fs::symlink(&file, &link).unwrap();
    project.run(&["fmt", "demo/src/link.rs"], 2);
    fs::hard_link(&file, project.0.path().join("other.rs")).unwrap();
    project.run(&["fmt", FILE], 2);
    fs::remove_file(project.0.path().join("other.rs")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o440)).unwrap();
    project.run(&["fmt", FILE], 2);

    assert_eq!(fs::read_to_string(&file).unwrap(), ORIGINAL);

    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    project.run(&["fmt", FILE], 0);

    assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o640);
    assert!(link.is_symlink());
}

#[rstest::rstest]
fn disabled_fix_vetoes_only_the_shared_gap(
    #[with("fn a() {}\nfn b() {\n    let n = 1;\n    return;\n}\n")] project: ProjectFixture,
) {
    project.write("tydi.toml", "fmt.thought_groups.blank_before_return.fix=false");

    let report = project.json(&["fmt", FILE], 1);

    assert_eq!(report["applied"], serde_json::json!([FILE]));
    assert_eq!(report["findings"].as_array().unwrap().len(), 2);
    assert_eq!(report["findings"][0]["line"], 5);
    assert_eq!(report["findings"][0]["correction"], "manual");
    assert_eq!(project.json(&["fmt", FILE], 1)["applied"], serde_json::json!([]));
}

#[rstest::rstest]
fn malformed_selection_prevents_batch_writes(#[with(ORIGINAL)] project: ProjectFixture) {
    project.write("demo/src/z.rs", "fn broken( {");

    let report = project.json(&["fmt", "demo/src"], 1);

    assert_eq!(report["applied"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(project.0.path().join(FILE)).unwrap(), ORIGINAL);
}

#[cfg(unix)]
#[rstest::rstest]
fn partial_failure_reports_only_completed_replacements(#[with(ORIGINAL)] project: ProjectFixture) {
    let root = project.0.path();

    project.write("demo/src/second.rs", ORIGINAL);
    project.write("demo/src/third.rs", ORIGINAL);
    fs::hard_link(root.join("demo/src/second.rs"), root.join("other.rs")).unwrap();

    let report = project.json(&["fmt", "demo/src"], 2);

    assert_eq!(report["applied"], serde_json::json!([FILE]));
    assert!(report["errors"][0].as_str().unwrap().contains("second.rs"));
    assert_ne!(fs::read_to_string(root.join(FILE)).unwrap(), ORIGINAL);
    assert_eq!(fs::read_to_string(root.join("demo/src/second.rs")).unwrap(), ORIGINAL);
    assert_eq!(fs::read_to_string(root.join("demo/src/third.rs")).unwrap(), ORIGINAL);
}

#[rstest::rstest]
#[case::alias("use std::line as here;\nfn a() {}\nfn b() { consume(here!()); }")]
#[case::inline("fn a() {} fn b() {}")]
#[case::mixed("fn a() {}\r\n\n\r\nfn b() {}")]
#[case::tracked("fn a() {}\n#[track_caller]\nfn b() {}")]
fn review_only_gaps_are_not_applied(#[case] source: &str) {
    let project = ProjectFixture::new(source);
    let report = project.json(&["fmt", FILE], 1);

    assert_eq!(report["edits"], serde_json::json!([]));
    assert_eq!(report["applied"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(project.0.path().join(FILE)).unwrap(), source);
}

#[rstest::rstest]
#[case::location("core::line /* hi */ !()")]
#[case::nested("outer!(column!())")]
#[case::bytes("include_bytes!(\"lib.rs\")")]
#[case::caller_location("std::panic::Location::caller()")]
fn source_observation_keeps_the_file_manual(#[case] expr: &str) {
    let source = format!("fn a() {{}}\nfn b() {{ use_it({expr}); }}\n");
    let project = ProjectFixture::new(&source);
    let report = project.json(&["fmt", FILE], 1);

    assert_eq!(report["applied"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(project.0.path().join(FILE)).unwrap(), source);
}

#[rstest::rstest]
#[case::declarations(ORIGINAL, "//! π\nfn alpha() {}\n\nfn beta() {}\n")]
#[case::modules("pub mod api;\nmod internal;\n", "pub mod api;\n\nmod internal;\n")]
#[case::mixed_bindings(
    "fn f() {\n    let x = 1;\n\n    let Some(y) = read() else {\n        return;\n    };\n    let z = 2;\n}\n",
    "fn f() {\n    let x = 1;\n    let Some(y) = read() else {\n        return;\n    };\n    let z = 2;\n}\n"
)]
#[case::shared(
    "fn f() {\n    let n = 1;\n    return;\n}\n",
    "fn f() {\n    let n = 1;\n\n    return;\n}\n"
)]
#[case::crlf(
    "\u{feff}fn f() {\r\n\tlet x = 1;\r\n\r\n\tlet y = 2;\r\n}",
    "\u{feff}fn f() {\r\n\tlet x = 1;\r\n\tlet y = 2;\r\n}"
)]
#[case::protected(
    "#[rustfmt::skip]\nfn a() { one(); return; }\nfn b() { opaque!{ a(); return; } }",
    "#[rustfmt::skip]\nfn a() { one(); return; }\n\nfn b() { opaque!{ a(); return; } }"
)]
fn validated_edits_match_written_bytes(#[case] before: &str, #[case] after: &str) {
    let project = ProjectFixture::new(before);
    let file = project.0.path().join(FILE);
    let check = project.json(&["fmt", "--check", "--diff", FILE], 1);
    let edits = check["edits"].as_array().unwrap();

    assert_eq!(fs::read_to_string(&file).unwrap(), before);
    assert_eq!(edits.len(), 1);
    assert_eq!(check["findings"][0]["correction"], "automatic");

    let mut expected = before.to_owned();
    let start = usize::try_from(edits[0]["start"].as_u64().unwrap()).unwrap();
    let end = usize::try_from(edits[0]["end"].as_u64().unwrap()).unwrap();

    expected.replace_range(start..end, edits[0]["replacement"].as_str().unwrap());

    assert_eq!(expected, after);

    let write = project.json(&["fmt", FILE], 0);

    assert_eq!(write["applied"], serde_json::json!([FILE]));
    assert_eq!(write["findings"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(&file).unwrap(), after);
    assert_eq!(project.json(&["fmt", FILE], 0)["applied"], serde_json::json!([]));

    project.run(&["fmt", "--check", FILE], 0);
}
