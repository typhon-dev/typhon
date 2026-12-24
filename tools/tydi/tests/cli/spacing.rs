//! Verify declaration boundaries, protected syntax and exact read-only previews.

use std::fs;

use super::Project;

#[test]
fn declaration_boundaries_keep_comments_attached() {
    let project = Project::new(
        "//! Library\nstruct A; // trailing\n/// leading\n#[derive(Debug)]\nstruct B;\n\ntrait T {\n fn a();\n fn b();\n}\n\nunsafe extern \"C\" {\n fn a();\n fn b();\n}\n",
    );

    let report = project.json(&["fmt", "--check", "demo/src"], 1);
    let issues = report["findings"].as_array().unwrap();

    assert_eq!(issues.len(), 3, "{report}");
    assert_eq!(issues[0]["line"], 3);
    assert!(issues.iter().all(|f| f["id"] == "spacing.declaration_spacing"));

    project.write("demo/src/lib.rs", "//! Header\nconst X:u8=0;\nconst Y:u8=0;\nstruct S {\n x:u8,\n y:u8,\n}\n\nenum E {\n A,\n B,\n}\n");
    project.run(&["fmt", "--check", "demo/src"], 0);
}

#[test]
fn every_sibling_pair_requires_exactly_one_blank_line() {
    let project = Project::new("//! Header\n");

    let declarations = [
        "type Alias = u8;",
        "struct Item;",
        "enum Choice {}",
        "union Value { n: u8 }",
        "trait Trait {}",
        "impl Item {}",
        "fn run() {}",
    ];

    for breaks in 1..=3 {
        let mut cases = vec![];

        for left in declarations {
            for right in declarations {
                let path = format!("demo/src/pair_{:02}.rs", cases.len());
                let source = format!("//! π\n{left}{}{right}\n", "\n".repeat(breaks));

                project.write(&path, &source);
                cases.push((path, source, left, right));
            }
        }

        let report =
            project.json(&["fmt", "--check", "--diff", "demo/src"], i32::from(breaks != 2));

        let issues = report["findings"].as_array().unwrap();

        for (path, source, _, _) in &cases {
            assert_eq!(fs::read_to_string(project.0.path().join(path)).unwrap(), *source);
        }

        if breaks == 2 {
            assert_eq!(issues.len(), 0);
            assert!(report.get("diffs").is_none());

            continue;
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
}

#[test]
fn non_declarations_interrupt_sibling_runs() {
    let project = Project::new(
        "//! Demo\nfn a() {}\nconst A: u8 = 1;\nfn b() {}\nmod child;\nfn c() {}\nopaque!();\nfn d() {}\n",
    );

    project.run(&["fmt", "--check", "demo/src"], 0);
}

#[test]
fn skip_paths_are_matched_by_segments_not_source_spelling() {
    let project = Project::new("");

    for attribute in [
        "rustfmt::skip",
        "rustfmt :: skip",
        "rustfmt /* keep */ :: skip",
        "cfg_attr(windows, cfg_attr(test, rustfmt::skip))",
    ] {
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

    project.write(
        "demo/src/lib.rs",
        "//! Demo\n#[other::rustfmt::skip]\nmod checked {\nfn a() {}\nfn b() {}\n}\n",
    );
    project.run(&["fmt", "--check", "demo/src"], 1);
}

#[test]
fn visibility_and_guard_boundaries_are_formatting_only() {
    let p = Project::new("");

    for (rule, bad, good) in [
        (
            "spacing.module_groups",
            "pub mod api;\nmod internal;\n",
            "pub mod api;\n\nmod internal;\n",
        ),
        (
            "spacing.import_groups",
            "#[cfg(test)] use a::One;\n#[cfg(test)] use b::Two;\nuse c::Three;\n",
            "#[cfg(test)] use a::One;\n#[cfg(test)] use b::Two;\n\nuse c::Three;\n",
        ),
        (
            "spacing.import_groups",
            "use a as _;\nuse b as _;\nuse c::Three;\n",
            "use a as _;\nuse b as _;\n\nuse c::Three;\n",
        ),
    ] {
        let args = ["fmt", "--check", "--rule", rule, "demo/src"];

        p.write("demo/src/lib.rs", bad);
        p.run(&["lint", "--rule", rule, "demo/src"], 2);
        p.run(&args, 1);
        p.write("demo/src/lib.rs", good);
        p.run(&args, 0);
    }

    p.write("demo/src/lib.rs", "#[macro_use] mod macros;\npub mod api;\n");
    p.run(&["fmt", "--check", "--rule", "spacing.module_groups", "demo/src"], 0);
}
