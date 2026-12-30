//! Verify declaration boundaries, protected syntax and exact read-only previews.

use std::fs;

use super::ProjectFixture;
use super::workspaces::project;

#[rstest::rstest]
fn declaration_boundaries_keep_comments_attached(
    #[with(
        "//! Library\nstruct A; // trailing\n/// leading\n#[derive(Debug)]\nstruct B;\n\ntrait T {\n fn a();\n fn b();\n}\n\nunsafe extern \"C\" {\n fn a();\n fn b();\n}\n"
    )]
    project: ProjectFixture,
) {
    let report = project.json(&["fmt", "--check", "demo/src"], 1);
    let issues = report["findings"].as_array().unwrap();

    assert_eq!(issues.len(), 3, "{report}");
    assert_eq!(issues[0]["line"], 3);
    assert!(issues.iter().all(|f| f["id"] == "spacing.declaration_spacing"));

    project.write("demo/src/lib.rs", "//! Header\nconst X:u8=0;\nconst Y:u8=0;\nstruct S {\n x:u8,\n y:u8,\n}\n\nenum E {\n A,\n B,\n}\n");
    project.run(&["fmt", "--check", "demo/src"], 0);
}

#[rstest::rstest]
#[case::missing(1)]
#[case::correct(2)]
#[case::extra(3)]
fn every_sibling_pair_requires_exactly_one_blank_line(
    #[with("//! Header\n")] project: ProjectFixture,
    #[case] breaks: usize,
) {
    let declarations = [
        "type Alias = u8;",
        "struct Item;",
        "enum Choice {}",
        "union Value { n: u8 }",
        "trait Trait {}",
        "impl Item {}",
        "fn run() {}",
    ];
    let mut cases = vec![];

    for left in declarations {
        for right in declarations {
            let path = format!("demo/src/pair_{:02}.rs", cases.len());
            let source = format!("//! π\n{left}{}{right}\n", "\n".repeat(breaks));

            project.write(&path, &source);
            cases.push((path, source, left, right));
        }
    }

    let report = project.json(&["fmt", "--check", "--diff", "demo/src"], i32::from(breaks != 2));
    let issues = report["findings"].as_array().unwrap();

    for (path, source, _, _) in &cases {
        assert_eq!(fs::read_to_string(project.0.path().join(path)).unwrap(), *source);
    }

    if breaks == 2 {
        assert_eq!(issues.len(), 0);
        assert!(report.get("diffs").is_none());

        return;
    }

    assert_eq!(issues.len(), cases.len());
    assert_eq!(report["diffs"].as_array().unwrap().len(), cases.len());

    for (index, (path, source, left, right)) in cases.iter().enumerate() {
        let issue = &issues[index];
        let marker = if breaks == 1 { "+" } else { "-" };
        let mut lines = vec![" //! π".to_owned(), format!(" {left}")];

        if breaks == 3 {
            lines.push(" ".to_owned());
        }

        lines.extend([marker.to_owned(), format!(" {right}"), " ".to_owned()]);

        assert_eq!(issue["id"], "spacing.declaration_spacing");
        assert_eq!(issue["path"], *path);
        assert_eq!(issue["start"], source.len() - right.len() - 1);
        assert_eq!(issue["end"], issue["start"]);
        assert_eq!(
            report["diffs"][index],
            serde_json::json!({"path": path, "line": 1, "lines": lines})
        );
    }
}

#[rstest::rstest]
fn non_declarations_interrupt_sibling_runs(
    #[with(
        "//! Demo\nfn a() {}\nconst A: u8 = 1;\nfn b() {}\nmod child;\nfn c() {}\nopaque!();\nfn d() {}\n"
    )]
    project: ProjectFixture,
) {
    project.run(&["fmt", "--check", "demo/src"], 0);
}

#[rstest::rstest]
#[case::exact("rustfmt::skip")]
#[case::spaces("rustfmt :: skip")]
#[case::comment("rustfmt /* keep */ :: skip")]
#[case::conditional("cfg_attr(windows, cfg_attr(test, rustfmt::skip))")]
fn skip_paths_are_matched_by_segments_not_source_spelling(
    project: ProjectFixture,
    #[case] attribute: &str,
) {
    let source =
        format!("//! Demo\n#[{attribute}]\nmod protected {{\nfn a() {{}}\nfn b() {{}}\n}}\n");

    project.write("demo/src/lib.rs", &source);

    let report = project.json(&["fmt", "--check", "--diff", "demo/src"], 0);

    assert!(report.get("diffs").is_none(), "{attribute}");
    assert_eq!(
        report["limitations"].as_array().unwrap().len(),
        usize::from(attribute.starts_with("cfg_attr"))
    );
}

#[rstest::rstest]
#[case::bindings(
    "fn f() {\nlet x = 1;\n\nlet y =\n  read();\nlet z = 3;\n}\n",
    "group_consecutive_bindings"
)]
#[case::parameterized(
    "#[rstest::rstest] fn t() {\nwork();\nassert!(true);\n}\n",
    "blank_before_assert_group"
)]
#[case::asynchronous(
    "#[tokio::test] async fn t() {\nwork();\nassert!(true);\n}\n",
    "blank_before_assert_group"
)]
fn uniform_statement_groups(#[case] text: &str, #[case] rule: &str) {
    let p = ProjectFixture::new(text);
    let report = p.json(&["fmt", "--check", "demo/src"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["id"], format!("thought_groups.{rule}"));
}

#[rstest::rstest]
fn unrelated_skip_path_does_not_protect_a_module(
    #[with("//! Demo\n#[other::rustfmt::skip]\nmod checked {\nfn a() {}\nfn b() {}\n}\n")] project: ProjectFixture,
) {
    project.run(&["fmt", "--check", "demo/src"], 1);
}

#[rstest::rstest]
fn visibility_boundaries_are_formatting_only(
    #[with("pub mod api;\nmod internal;\n")] project: ProjectFixture,
) {
    let rule = "spacing.module_groups";
    let args = ["fmt", "--check", "--rule", rule, "demo/src"];

    project.run(&["lint", "--rule", rule, "demo/src"], 2);
    project.run(&args, 1);
    project.write("demo/src/lib.rs", "pub mod api;\n\nmod internal;\n");
    project.run(&args, 0);
    project.write("demo/src/lib.rs", "#[macro_use] mod macros;\npub mod api;\n");
    project.run(&args, 0);
}
