//! Check immutable inputs, deterministic merging and malformed text through public entry points.

use std::{fs, path, process};

use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use tydi::analysis::{self, Request};
use tydi::rules::Domain;

use super::workspaces::project;
use super::{LIBRARY, Layout, POLICY, ProjectFixture};

#[rstest::rstest]
fn all_registered_rules_check_fix_permissions_and_preserve_malformed_inputs(
    #[from(project)]
    #[with(LIBRARY, Layout::Workspace)]
    p: ProjectFixture,
) {
    p.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition.workspace=true\n[lints]\nworkspace=true\n");
    p.write("demo/src/lib.rs", "//! Demo\nmod alpha;\nmod beta;\n");
    p.write("tydi.toml", POLICY);

    let resolved = p.run(&["config", "show"], 0);
    let groups = toml::from_str::<toml::Table>(&resolved).unwrap();

    for (command, categories) in &groups {
        for (category, group) in categories.as_table().unwrap() {
            for (name, rule) in group.as_table().unwrap() {
                p.exercise_rule(command, category, name, rule);
            }
        }
    }
}

#[rstest::rstest]
#[case::lint(&["lint", "demo/src"])]
#[case::format(&["fmt", "--check", "demo/src"])]
fn disabled_catalog_leaves_only_mandatory_syntax_errors(
    #[from(project)]
    #[with("fn z<'a>() {}\nfn a() { let x=Vec::new(); return; }\n")]
    p: ProjectFixture,
    #[case] args: &[&str],
) {
    let defaults = p.run(&["config", "show"], 0);
    let groups = toml::from_str::<toml::Table>(&defaults).unwrap();
    let mut overrides = vec![];

    for (command, categories) in &groups {
        for (category, group) in categories.as_table().unwrap() {
            for rule in group.as_table().unwrap().keys() {
                overrides.push(format!("{command}.{category}.{rule}.enabled = false"));
            }
        }
    }

    p.write("tydi.toml", &overrides.join("\n"));
    p.run(args, 0);
    p.write("demo/src/lib.rs", "fn broken( {\n");

    let report = p.json(args, 1);

    assert_eq!(report["findings"][0]["id"], "source.invalid_syntax");
    assert!(
        report["findings"].as_array().unwrap().iter().all(|f| f["id"] == "source.invalid_syntax")
    );
}

#[rstest::rstest]
fn malformed_and_unicode_sources_are_deterministic_and_read_only(project: ProjectFixture) {
    let paths = [path::PathBuf::from("demo/src/lib.rs")];
    let root = project.0.path().canonicalize().unwrap();
    let mut runner = TestRunner::deterministic();

    runner
        .run(&(".{0,80}", any::<bool>()), |(text, format)| {
            let domain = if format { Domain::Format } else { Domain::Lint };
            let request = Request { paths: &paths, domain, preview: format, ..Request::default() };

            project.write("demo/src/lib.rs", &text);

            let run = || serde_json::to_value(analysis::analyze(&root, request).unwrap()).unwrap();
            let result = run();

            prop_assert_eq!(&result, &run());
            prop_assert_eq!(&result["applied"], &serde_json::json!([]));
            prop_assert_eq!(fs::read_to_string(root.join(&paths[0])).unwrap(), text);

            Ok(())
        })
        .unwrap();
}

#[rstest::rstest]
fn module_docs_report_snapshot(#[with("fn first() {}\nfn second() {}\n")] project: ProjectFixture) {
    let report =
        project.json(&["lint", "--rule", "source.missing_module_docs", "demo/src/lib.rs"], 1);

    insta::assert_snapshot!(report["findings"][0].to_string(), @r#"{"column":1,"confidence":"confirmed","correction":"manual","end":0,"id":"source.missing_module_docs","line":1,"message":"Begin the file with //! documentation describing its responsibility.","path":"demo/src/lib.rs","severity":"error","start":0}"#);
}

#[rstest::rstest]
#[case::lint(Domain::Lint)]
#[case::format(Domain::Format)]
fn overlapping_selections_read_and_parse_once(
    #[with("//! Header\nmod second;\n")] project: ProjectFixture,
    #[case] domain: Domain,
) {
    let root = project.0.path().canonicalize().unwrap();
    let paths = [path::PathBuf::from("demo/src/lib.rs"), path::PathBuf::from("demo/src")];

    project.write("demo/src/second.rs", "//! Second\n");

    let request = Request { paths: &paths, domain, ..Request::default() };
    let report = analysis::analyze(&root, request).unwrap();

    assert_eq!(report.work.files, 2);
    assert_eq!(report.work.reads, 2);
    assert_eq!(report.work.parses, 2);
    assert_eq!(report.work.indexes, usize::from(domain == Domain::Lint));
}

#[rstest::rstest]
#[case::lint(&["lint"])]
#[case::format(&["fmt", "--check", "--diff"])]
fn worker_order_is_stable(
    #[with("fn first() {}\nfn second() {}\n")] project: ProjectFixture,
    #[case] args: &[&str],
) {
    project.write("demo/src/b.rs", "fn f(){ work(); return; }\n");

    let mut expected = None;

    for count in [None, Some("1"), Some("2")] {
        for i in 0..10 {
            let mut command = process::Command::new(env!("CARGO_BIN_EXE_tydi"));
            let mut paths = ["demo/src/lib.rs", "demo/src/b.rs", "demo/src"];

            command.env_remove("RAYON_NUM_THREADS");
            command.envs(count.map(|value| ("RAYON_NUM_THREADS", value)));

            paths.rotate_left(i % 3);

            let output = command
                .current_dir(project.0.path())
                .args(args)
                .args(paths)
                .args(["-m", "json"])
                .output()
                .unwrap();

            assert_eq!(output.status.code(), Some(1));
            assert_eq!(output.stderr, b"");
            assert_eq!(expected.get_or_insert_with(|| output.stdout.clone()), &output.stdout);
        }
    }
}
