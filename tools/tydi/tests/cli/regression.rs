//! Check immutable inputs, deterministic merging and malformed text through public entry points.

use std::{fs, path, process};

use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use tydi::analysis::{self, Request};
use tydi::rules::Domain;

use super::Project;

const POLICY: &str = "imports.rules.qualified_macros.settings.paths=['diagnostics::info']
features.rules.forwarding.settings.chains=[['demo/send','provider/export']]
features.rules.optional_dependency_gate.settings.packages=['provider']
dependencies.rules.direction.settings.forbidden=[['provider','demo']]
dependencies.rules.binary_only.settings.packages=['anyhow']
dependencies.rules.tool_dependency.settings.packages=['demo']\n";

fn exercise_rule(p: &Project, category: &str, name: &str) {
    let id = format!("{category}.{name}");
    let manifest = matches!(category, "dependencies" | "features" | "workspace");
    let file = if manifest { "demo/Cargo.toml" } else { "demo/src/lib.rs" };
    let clean = fs::read_to_string(p.0.path().join(file)).unwrap();

    let args = if matches!(category, "spacing" | "thought_groups") {
        vec!["fmt", "--check", "--rule", &id, file]
    } else {
        vec!["lint", "--rule", &id, file]
    };

    p.write("tydi.toml", POLICY);

    let report = p.json(&args, 0);

    assert_eq!(report["findings"], serde_json::json!([]), "{id}");

    let broken = if manifest { "[package" } else { "//! Demo\nfn broken( {\n" };

    p.write(file, broken);

    let report = p.json(&args, if manifest { 2 } else { 1 });

    assert_eq!(report["edits"], serde_json::json!([]));
    assert_eq!(report["applied"], serde_json::json!([]));
    assert_eq!(fs::read_to_string(p.0.path().join(file)).unwrap(), broken);
    assert!(report["findings"].as_array().unwrap().iter().all(|f| f["id"] == "source.parse"));

    p.write(file, &clean);
    p.write("tydi.toml", &format!("{POLICY}{category}.rules.{name}.enabled=false\n"));
    p.json(&args, 2);
    p.write("tydi.toml", &format!("{POLICY}{category}.rules.{name}.fix=true\n"));
    p.json(&args, 2);
}

#[test]
fn all_registered_rules_reject_unsafe_settings_and_preserve_malformed_inputs() {
    let p = Project::workspace();

    p.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n[lints]\nworkspace=true\n[dependencies]\nprovider={workspace=true,optional=true}\n[features]\nprovider=['dep:provider']\nsend=['provider/export']\n");
    p.write("demo/src/lib.rs", "//! Demo\nfn alpha() {}\n\nfn beta() {}\n");
    p.write("tydi.toml", POLICY);

    let resolved = p.run(&["config", "show"], 0);
    let groups = toml::from_str::<toml::Table>(&resolved).unwrap();

    for (category, group) in &groups {
        for (name, rule) in group["rules"].as_table().unwrap() {
            assert_eq!(rule["enabled"].as_bool(), Some(true), "{category}.{name}");

            exercise_rule(&p, category, name);
        }
    }
}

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
