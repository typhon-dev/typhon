//! Check immutable inputs, deterministic merging and malformed text through public entry points.

use std::{fs, path, process};

use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use tydi::analysis::{self, Request};
use tydi::rules::Domain;

use super::Project;

#[test]
fn disabled_catalog_leaves_only_mandatory_syntax_errors() {
    let p = Project::new("fn z<'a>() {}\nfn a() { let x=Vec::new(); return; }\n");
    let defaults = p.run(&["config", "show"], 0);
    let groups = toml::from_str::<toml::Table>(&defaults).unwrap();
    let mut overrides = vec![];

    for (category, group) in &groups {
        for rule in group["rules"].as_table().unwrap().keys() {
            if category != "source" || rule != "parse" {
                overrides.push(format!("{category}.rules.{rule}.enabled = false"));
            }
        }
    }

    p.write("tydi.toml", &overrides.join("\n"));
    p.run(&["lint", "demo/src"], 0);
    p.run(&["fmt", "--check", "demo/src"], 0);
    p.write("demo/src/lib.rs", "fn broken( {\n");

    for args in [vec!["lint", "demo/src"], vec!["fmt", "--check", "demo/src"]] {
        let report = p.json(&args, 1);

        assert!(report["findings"].as_array().unwrap().iter().all(|f| f["id"] == "source.parse"));
    }
}

#[test]
fn malformed_and_unicode_sources_are_deterministic_and_read_only() {
    let project = Project::new("");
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
            prop_assert_eq!(&result["edits"], &serde_json::json!([]));
            prop_assert_eq!(fs::read_to_string(root.join(&paths[0])).unwrap(), text);

            Ok(())
        })
        .unwrap();
}

#[test]
fn overlapping_selections_read_and_parse_once() {
    let project = Project::new("//! Header\nmod second;\n");
    let root = project.0.path().canonicalize().unwrap();
    let paths = [path::PathBuf::from("demo/src/lib.rs"), path::PathBuf::from("demo/src")];

    project.write("demo/src/second.rs", "//! Second\n");

    for domain in [Domain::Lint, Domain::Format] {
        let request = Request { paths: &paths, domain, ..Request::default() };
        let report = analysis::analyze(&root, request).unwrap();

        assert_eq!(report.work.files, 2);
        assert_eq!(report.work.reads, 2);
        assert_eq!(report.work.parses, 2);
        assert_eq!(report.work.indexes, usize::from(domain == Domain::Lint));
    }
}

#[test]
fn report_snapshot_and_worker_order_are_stable() {
    let project = Project::new("fn first() {}\nfn second() {}\n");

    project.write("demo/src/b.rs", "fn f(){ work(); return; }\n");

    for args in [vec!["lint"], vec!["fmt", "--check", "--diff"]] {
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
                    .args(&args)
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

    let report = project.json(&["lint", "--rule", "source.module_docs", "demo/src/lib.rs"], 1);

    insta::assert_snapshot!(report["findings"][0].to_string(), @r#"{"column":1,"confidence":"confirmed","correction":"manual","end":0,"id":"source.module_docs","line":1,"message":"Begin the file with //! documentation describing its responsibility.","path":"demo/src/lib.rs","severity":"error","start":0}"#);
}
