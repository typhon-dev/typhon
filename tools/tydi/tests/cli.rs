//! Exercise the installed command boundary in isolated Rust 2024 workspaces.

#[path = "cli/config.rs"]
mod config;
#[path = "cli/inputs.rs"]
mod inputs;
#[path = "cli/manifests.rs"]
mod manifests;
#[path = "cli/modules.rs"]
mod modules;
#[path = "cli/regression.rs"]
mod regression;
#[path = "cli/spacing.rs"]
mod spacing;
#[path = "cli/structure.rs"]
mod structure;
#[path = "cli/testing.rs"]
mod testing;

use std::{fs, process};

use ra_ap_syntax::{Edition, SourceFile};
use serde_json::Value;

// Keep dependency markers together rather than interleaving them with named imports.
#[rustfmt::skip]
use {
    annotate_snippets as _,
    cargo_metadata as _,
    clap as _,
    rayon as _,
    serde as _,
    similar as _,
    criterion as _,
    toml_edit as _,
    walkdir as _,
};

struct Project(tempfile::TempDir);

impl Project {
    fn new(source: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let project = Self(root);

        project.write("Cargo.toml", "[workspace]\nmembers = ['demo']\nresolver = '3'\n");
        fs::create_dir_all(project.0.path().join("demo/src")).unwrap();
        project
            .write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n");
        project.write("demo/src/lib.rs", source);

        project
    }

    fn workspace() -> Self {
        let p = Self::new("//! Library\n");

        p.write("Cargo.toml", "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.lints.rust]\nunsafe_code='deny'\n[workspace.dependencies]\nprovider={path='provider'}\n");
        fs::create_dir_all(p.0.path().join("provider/src")).unwrap();
        p.write("provider/src/lib.rs", "//! Provider\n");
        p.write(
            "provider/Cargo.toml",
            "[package]\nname='provider'\nversion='0.1.0'\nedition='2024'\n[features]\nexport=[]\n",
        );

        p
    }

    fn json(&self, args: &[&str], code: i32) -> Value {
        let mut flags = args.to_vec();

        flags.extend(["--message-format", "json"]);

        let output = self.run(&flags, code);
        let report: Value = serde_json::from_str(&output).unwrap();

        assert_eq!(report["exit_code"], code);

        report
    }

    fn rule(&self, id: &str, source: &str, count: usize) {
        self.write("demo/src/lib.rs", source);

        let report = self.json(&["lint", "--rule", id, "demo/src/lib.rs"], i32::from(count != 0));
        let findings = report["findings"].as_array().unwrap();

        assert_eq!(findings.len(), count, "{source}: {report}");
        assert!(findings.iter().all(|item| item["id"] == id && item["severity"] == "error"));
        assert_eq!(report["edits"], serde_json::json!([]));
    }

    fn run(&self, args: &[&str], code: i32) -> String {
        let result = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
            .current_dir(self.0.path())
            .args(args)
            .output()
            .unwrap();

        assert_eq!(result.status.code(), Some(code), "{args:?}: {result:?}");

        String::from_utf8(result.stdout).unwrap()
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.path().join(file), text).unwrap();
    }
}

#[test]
fn authored_data_modules_are_not_fixture_inputs() {
    let project = Project::new("//! Demo\nmod data;\n");

    fs::create_dir_all(project.0.path().join("demo/src/data")).unwrap();
    fs::create_dir_all(project.0.path().join("demo/tests/fixtures/data")).unwrap();
    project.write("demo/src/data/owned.rs", "fn missing_docs() {}\n");
    project.write("demo/tests/fixtures/data/invalid.rs", "fn ???");

    let report = project.json(&["lint", "-p", "demo"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["path"], "demo/src/data/owned.rs");
}

#[test]
fn command_boundary() {
    let project = Project::new("//! Library\n");

    assert!(project.run(&["--help"], 0).contains("lint"));

    project.run(&["lint", "--unknown"], 2);
    project.run(&["lint", "--workspace", "demo"], 2);
    project.run(&["lint", "--package", "missing"], 2);
    project.run(&["lint", "--rule", "unknown.rule"], 2);
    project.run(&["lint", "--package", "demo"], 0);

    assert!(project.run(&["explain", "source.module_docs"], 0).contains("//!"));
}

#[test]
fn file_limits_and_bom() {
    let project = Project::new("");

    for (lines, expected, code) in [
        (500, None, 0),
        (501, Some("file_lines.cohesion"), 0),
        (999, Some("file_lines.cohesion"), 0),
        (1000, Some("file_lines.excessive"), 1),
    ] {
        let source = format!("\u{feff}//! Documentation\r\n{}// end", "\r\n".repeat(lines - 2));

        project.write("demo/src/lib.rs", &source);

        let report = project.json(&["lint", "demo/src/lib.rs"], code);

        assert_eq!(report["findings"].as_array().unwrap().len(), usize::from(expected.is_some()));
        assert_eq!(report["findings"][0]["id"].as_str(), expected);
    }
}

#[test]
fn format_check_shows_context_without_modifying_source() {
    let original = "//! Library\nfn a() {}\nfn b() {}\n";
    let project = Project::new(original);
    let file = project.0.path().join("demo/src/lib.rs").canonicalize().unwrap();
    let diff = project.run(&["fmt", "--check", "demo/src/lib.rs"], 1);

    assert_eq!(
        diff,
        format!("Diff in {}:1:\n //! Library\n fn a() {{}}\n+\n fn b() {{}}\n \n", file.display())
    );
    assert_eq!(fs::read_to_string(&file).unwrap(), original);

    project.run(&["lint", "--fix", "demo/src/lib.rs"], 2);
    project.run(&["fmt", "demo/src/lib.rs"], 2);
}

#[test]
fn independent_rules_share_one_boundary() {
    let project = Project::new("//! π\nfn f() {\n    let a = 1;\n    return;\n}\n");
    let report = project.json(&["fmt", "--check", "demo/src"], 1);

    assert_eq!(report["findings"][0]["id"], "thought_groups.blank_after_binding_group");
    assert_eq!(report["findings"][1]["id"], "thought_groups.blank_before_return");
    assert_eq!(report["findings"][0]["start"], 35);
    assert_eq!(report["findings"][0]["column"], 5);
    assert_eq!(
        project.run(&["fmt", "--check", "demo/src"], 1).lines().filter(|l| *l == "+").count(),
        1
    );

    project.write("tydi.toml", "[thought_groups.rules]\nblank_before_return.enabled=false\nblank_after_binding_group.enabled=false\n");
    project.run(&["fmt", "--check", "demo/src"], 0);
}

#[test]
fn invalid_input_is_not_a_clean_or_partial_scan() {
    let project = Project::new("//! Library\n");

    project.write("demo/src/other.txt", "not Rust");
    project.json(&["lint", "demo/src/lib.rs", "demo/src/other.txt"], 2);
    project.json(&["fmt", "--check", "--rule", "source.module_docs", "demo/src"], 2);
    project.write("tydi.toml", "[source.rules]\nparse.enabled = false\n");
    project.json(&["lint", "demo/src"], 2);
}

#[test]
fn lint_and_format_are_disjoint_except_for_syntax_errors() {
    let project = Project::new("//! Library\nfn f() {\n    run();\n    if true {}\n}\n");
    let lint = project.json(&["lint", "demo/src"], 0);
    let fmt = project.json(&["fmt", "--check", "demo/src"], 1);

    assert_eq!(lint["findings"].as_array().unwrap().len(), 0);
    assert_eq!(fmt["findings"][0]["id"], "thought_groups.blank_before_block");

    project.run(&["lint", "-m", "short", "demo/src"], 0);
    project.run(&["lint", "--rule", "thought_groups.blank_before_block", "demo/src"], 2);
    project.run(&["check", "demo/src"], 2);
    project.run(&["lint", "--diff", "demo/src"], 2);

    let rule = project.run(&["explain", "thought_groups.blank_before_block"], 0);

    assert!(rule.contains("tydi fmt --check"));
    assert!(project.run(&["explain", "source.module_docs"], 0).contains("tydi lint"));

    project.write("demo/src/lib.rs", "fn demo() {}\n");
    project.run(&["fmt", "--check", "demo/src"], 0);
    project.run(&["lint", "demo/src"], 1);
    project.write("demo/src/lib.rs", "//! Library\nfn broken( {\n");

    let lint = project.json(&["lint", "demo/src"], 1);
    let fmt = project.json(&["fmt", "--check", "demo/src"], 1);

    assert_eq!(lint["findings"], fmt["findings"]);
    assert_eq!(lint["findings"][0]["id"], "source.parse");
}

#[test]
fn lint_uses_compiler_diagnostics_on_stderr() {
    let project = Project::new("fn f() {}\n");

    let output = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
        .current_dir(project.0.path())
        .args(["lint", "demo/src/lib.rs"])
        .output()
        .unwrap();

    assert_eq!(output.stdout, b"");

    let error = String::from_utf8(output.stderr).unwrap();

    assert_eq!(
        error,
        "error: Begin the file with //! documentation describing its responsibility.\n --> demo/src/lib.rs:1:1\n  |\n1 | fn f() {}\n  | ^\n  |\n  = note: `source.module_docs` is set to `error`\n\nerror: aborting due to 1 previous error\n\n"
    );
}

#[test]
fn lossless_rust_2024() {
    let source = "//! π\r\nfn f() { let r#gen = 1; /* retained */ }\r\n";
    let parsed = SourceFile::parse(source, Edition::Edition2024);

    assert_eq!(parsed.errors(), []);
    assert_eq!(parsed.syntax_node().to_string(), source);
    assert_ne!(SourceFile::parse("fn f( {", Edition::Edition2024).errors(), []);
}

#[test]
fn malformed_rust_blocks_formatting() {
    let project = Project::new("//! module\nfn f() {}\nfn g( {\n");
    let report = project.json(&["fmt", "--check", "demo/src/lib.rs"], 1);
    let errors = report["findings"].as_array().unwrap();

    assert_ne!(errors.len(), 0);
    assert!(errors.iter().all(|f| f["id"] == "source.parse"));
}

#[test]
fn multiple_hunks_preserve_line_numbers_and_context() {
    let project = Project::new(
        "//! Header\nfn a() {}\nfn b() {}\n\nconst A: u8 = 1;\nconst B: u8 = 2;\nconst C: u8 = 3;\nconst D: u8 = 4;\n\nfn c() {}\n\n\nfn d() {}\n",
    );

    let report = project.json(&["fmt", "--check", "--diff", "demo/src"], 1);
    let hunks = report["diffs"].as_array().unwrap();

    assert_eq!(hunks.len(), 2);
    assert_eq!(hunks[0]["line"], 1);
    assert_eq!(hunks[0]["lines"][2], "+");
    assert_eq!(hunks[1]["line"], 8);
    assert!(hunks[1]["lines"].as_array().unwrap().iter().any(|line| line == "-"));
}

#[test]
fn paths_are_deduplicated_and_stable() {
    let project = Project::new("");

    project.write("demo/src/a.rs", "fn a() {}\n");

    let report = project.json(&["lint", "demo/src/lib.rs", "demo/src"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 2);
    assert_eq!(report["findings"][0]["path"], "demo/src/a.rs");
    assert_eq!(report, project.json(&["lint", "demo/src", "demo/src/a.rs"], 1));

    project.json(&["lint", "demo/src/lib.rs", "missing.rs"], 2);
}

#[test]
fn protected_contexts_and_trailing_comments() {
    let source = "//! Demo\n#[rustfmt::skip]\nfn f() {\n    let a = 1;\n    return;\n}\n\nfn g() {\n    let a = 1; // trailing\n\n    // SAFETY: owned value\n    let b = 2;\n}\n";
    let project = Project::new(source);

    project.run(&["fmt", "--check", "demo/src"], 0);
}

#[test]
fn short_messages_are_one_location_per_diagnostic() {
    let project = Project::new("fn f() {}\n");

    for option in ["-m", "--message-format"] {
        let output = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
            .current_dir(project.0.path())
            .args(["lint", option, "short", "demo/src/lib.rs"])
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(1));
        assert_eq!(output.stdout, b"");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            "demo/src/lib.rs:1:1: error: Begin the file with //! documentation describing its responsibility.\nerror: aborting due to 1 previous error\n"
        );
    }
}

#[test]
fn short_warning_colors_only_the_level() {
    let project = Project::new("fn demo() {}\n");

    project.write("tydi.toml", "source.rules.module_docs.severity = 'warning'");

    let output = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
        .current_dir(project.0.path())
        .args(["lint", "-m", "short", "--color=always", "demo/src"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "demo/src/lib.rs:1:1: \x1b[1m\x1b[33mwarning\x1b[0m: Begin the file with //! documentation describing its responsibility.\n\x1b[1m\x1b[33mwarning\x1b[0m: 1 warning emitted\n"
    );
}

#[test]
fn source_observation_is_never_an_automatic_edit() {
    let source = "//! Library\r\nfn f() {\r\n    let n = line!();\r\n    return;\r\n}\r\nfn g() { opaque!(column!()); }\r\n";
    let project = Project::new(source);
    let report = project.json(&["fmt", "--check", "--diff", "demo/src"], 1);

    assert_eq!(report["edits"].as_array().unwrap().len(), 0);
    assert_ne!(report["diffs"].as_array().unwrap().len(), 0);
    assert_eq!(fs::read_to_string(project.0.path().join("demo/src/lib.rs")).unwrap(), source);
}

#[test]
fn statement_constraints_are_independently_selectable() {
    let project = Project::new("");

    for (rule, body) in [
        ("blank_before_multiline_let", "x();\nlet v =\n  1;"),
        ("blank_after_multiline_let", "let v =\n  1;\nx();"),
        ("blank_before_binding_group", "x();\nlet a = 1;"),
        ("blank_after_binding_group", "let a = 1;\nx();"),
        ("blank_before_tail_expr", "x();\ny()"),
        ("blank_before_return", "x();\nreturn"),
        ("blank_before_break", "loop { x();\nbreak; }"),
        ("blank_before_continue", "loop { x();\ncontinue; }"),
        ("blank_before_block", "x();\nif true {}"),
        ("blank_after_block", "while true {}\nx();"),
        ("group_consecutive_bindings", "let x = 1;\n\nlet y = 2;"),
        ("blank_before_assert_group", "x();\nassert!(true);"),
        ("blank_after_assert_group", "assert!(true);\nx();"),
        ("group_consecutive_asserts", "assert!(true);\n\nassert!(false);"),
    ] {
        project.write("demo/src/lib.rs", &format!("#[test]\nfn demo() {{\n{body}\n}}\n"));

        let id = format!("thought_groups.{rule}");
        let report = project.json(&["fmt", "--check", "--rule", &id, "demo/src"], 1);
        let findings = report["findings"].as_array().unwrap();

        assert_eq!(findings.len(), 1, "{report}");
        assert_eq!(findings[0]["id"], id);
    }
}

#[test]
fn terminal_colors_match_compiler_and_formatter_streams() {
    let project = Project::new("fn a() {}\nfn b() {}\n\n\nfn c() {}\n");

    let diagnostics = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
        .current_dir(project.0.path())
        .args(["lint", "--color", "always", "--rule", "source.module_docs", "demo/src"])
        .output()
        .unwrap();

    let stderr = String::from_utf8(diagnostics.stderr).unwrap();

    assert_eq!(diagnostics.status.code(), Some(1));
    assert!(stderr.starts_with("\x1b[1m\x1b[91merror\x1b[0m\x1b[1m: "), "{stderr:?}");
    assert!(stderr.contains("\x1b[1m\x1b[94m--> \x1b[0m"));
    assert!(stderr.contains("\x1b[1m\x1b[91m^\x1b[0m"));
    assert!(stderr.contains("\x1b[1mnote\x1b[0m:"));
    assert!(stderr.ends_with(
        "\x1b[1m\x1b[91merror\x1b[0m\x1b[1m: aborting due to 1 previous error\x1b[0m\n\n"
    ));

    let diff = project.run(&["fmt", "--check", "--color=always", "demo/src"], 1);
    let plain = project.run(&["fmt", "--check", "--color=never", "demo/src"], 1);

    assert!(diff.starts_with("Diff in "));
    assert!(diff.contains("\x1b[32m+\n\x1b(B\x1b[m"));
    assert!(diff.contains("\x1b[31m-\n\x1b(B\x1b[m"));
    assert_eq!(plain, project.run(&["fmt", "--check", "demo/src"], 1));
    assert!(!plain.contains('\x1b'));
    assert_eq!(
        project.json(&["fmt", "--check", "--color=always", "demo/src"], 1),
        project.json(&["fmt", "--check", "demo/src"], 1)
    );
}

#[test]
fn test_assertions_group_but_macros_and_strings_are_opaque() {
    let project = Project::new(
        "#[test]\nfn t() {\n    run();\n    assert!(true);\n\n    assert_eq!(\n        1, 1\n    );\n    done();\n}\n",
    );

    let report = project.json(&["fmt", "--check", "demo/src"], 1);

    assert_eq!(report["findings"][0]["id"], "thought_groups.blank_before_assert_group");
    assert_eq!(report["findings"][1]["id"], "thought_groups.group_consecutive_asserts");
    assert_eq!(report["findings"][2]["id"], "thought_groups.blank_after_assert_group");

    project.write("demo/src/lib.rs", "fn t() {\n    run();\n    assert!(true);\n    custom! { let x=1; return; }\n    log(\"return;\");\n}\n");
    project.run(&["fmt", "--check", "demo/src"], 0);
}
