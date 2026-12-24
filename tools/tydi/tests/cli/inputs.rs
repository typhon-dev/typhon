//! Verify source discovery, read failures and narrow formatting selections.

use std::{fs, process};

use super::Project;

#[test]
fn explicit_paths_require_rust_inputs_and_no_cargo() {
    let project = Project::new("//! Library\n");
    let root = project.0.path();

    for dir in ["empty", "generated", "target", "vendor"] {
        fs::create_dir(root.join(dir)).unwrap();
    }

    project.write("generated/data.rs", "???");
    project.write("target/output.rs", "???");
    project.write("vendor/other.rs", "???");

    let result = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
        .current_dir(root)
        .env("CARGO", root.join("nonexistent"))
        .args(["lint", "."])
        .output()
        .unwrap();

    assert!(result.status.success(), "{result:?}");

    project.run(&["lint", ""], 2);

    for input in ["empty", "..", "generated/data.rs", "target", "vendor"] {
        project.json(&["lint", "demo/src", input], 2);
    }
}

#[test]
fn literal_includes_do_not_require_module_headers() {
    let project = Project::new("//! Library\ninclude!(\"part.rs\");\n");

    project.write("demo/src/part.rs", "fn helper() {}\n");
    project.write("demo/src/other.rs", "fn other() {}\n");

    let report = project.json(&["lint", "--rule", "source.module_docs", "demo/src"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["path"], "demo/src/other.rs");

    project.write("demo/src/lib.rs", "//! Library\ninclude_str!(\"part.rs\");\n");

    let report = project.json(&["lint", "--rule", "source.module_docs", "demo/src"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 2);
}

#[test]
fn mixed_reads_retain_findings_but_operational_failure_wins() {
    let project = Project::new("\u{feff}fn demo() {}\n");

    fs::write(project.0.path().join("demo/src/bad.rs"), [0xff]).unwrap();

    let report = project.json(&["lint", "--color=always", "demo/src"], 2);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["path"], "demo/src/lib.rs");
    assert_eq!(report["findings"][0]["id"], "source.module_docs");
    assert_eq!(report["findings"][0]["start"], 3);
    assert_eq!(report["findings"][0]["column"], 2);
    assert!(report["errors"][0].as_str().unwrap().starts_with("demo/src/bad.rs:"));
    assert!(!report.to_string().contains("\\u001b"));
}

#[test]
fn package_includes_nonstandard_targets_without_running_build_scripts() {
    let project = Project::new("//! Library\n");

    project.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\nbuild='build.rs'\n[[bin]]\nname='example'\npath='custom.rs'\n");
    project.write("demo/custom.rs", "fn main() {}\n");
    project.write("demo/build.rs", "//! Build\nfn main() { panic!() }\n");

    let report = project.json(&["lint", "--rule", "source.module_docs", "-p", "demo"], 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["path"], "demo/custom.rs");
}

#[cfg(unix)]
#[test]
fn symlinks_cannot_expand_scope() {
    use std::os::unix::fs as unix_fs;

    let project = Project::new("//! Demo\n");
    let other = Project::new("fn invalid(\n");

    unix_fs::symlink(other.0.path(), project.0.path().join("demo/src/out")).unwrap();
    project.run(&["lint", "demo/src"], 0);
    project.json(&["lint", "demo/src/out/demo/src/lib.rs"], 2);
}

#[test]
fn thought_group_controls_do_not_pad_edges_or_reclassify_transfers() {
    let project = Project::new("");

    for body in [
        "",
        "return",
        "loop { break }",
        "loop { continue }",
        "{ let a = 1; }",
        "assert!(true);\n\nassert!(false);",
        "opaque! { let x = 1; return; }",
        "let x = 1;\n\n// explanation\nlet y = 2;",
    ] {
        project.write("demo/src/lib.rs", &format!("fn demo() {{ {body} }}\n"));
        project.run(&["fmt", "--check", "demo/src"], 0);
    }

    project.write("demo/src/lib.rs", "fn demo() { loop { a(); break }\n\na(); return }\n");
    project
        .run(&["fmt", "--check", "--rule", "thought_groups.blank_before_tail_expr", "demo/src"], 0);
}

#[test]
fn uncertain_assertions_and_source_observers_are_never_rewritten() {
    let project = Project::new(
        "macro_rules! assert { ($e:expr) => {} }\n#[test] fn t() { run(); assert!(ok); }\n",
    );

    project.run(
        &["fmt", "--check", "--rule", "thought_groups.blank_before_assert_group", "demo/src"],
        0,
    );

    for expr in
        ["line!()", "column!()", "tracked_caller()", "include_str!(\"lib.rs\")", "opaque!()"]
    {
        let source =
            format!("//! Demo\r\nfn t() {{\r\n    let position = {expr};\r\n    return;\r\n}}\r\n");

        project.write("demo/src/lib.rs", &source);

        let report = project.json(&["fmt", "--check", "--diff", "demo/src"], 1);

        assert_eq!(report["edits"], serde_json::json!([]));
        assert_eq!(report["applied"], serde_json::json!([]));
        assert_eq!(fs::read_to_string(project.0.path().join("demo/src/lib.rs")).unwrap(), source);
    }
}
