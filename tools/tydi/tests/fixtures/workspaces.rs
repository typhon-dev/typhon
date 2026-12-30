//! Provide a fresh one- or two-member Cargo workspace for each CLI case.

use std::{fs, process};

use serde_json::Value;

use super::{INACTIVE, POLICY};

pub(super) enum Layout {
    Demo,
    Features,
    InactiveAlias,
    Workspace,
}

pub(super) struct ProjectFixture(pub(super) tempfile::TempDir);

impl ProjectFixture {
    pub(super) fn new(source: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let project = Self(root);

        project.write("Cargo.toml", "[workspace]\nmembers = ['demo']\nresolver = '3'\n[workspace.package]\nedition='2024'\n");
        fs::create_dir_all(project.0.path().join("demo/src")).unwrap();
        project.write(
            "demo/Cargo.toml",
            "[package]\nname='demo'\nversion='0.1.0'\nedition.workspace=true\n",
        );
        project.write("demo/src/lib.rs", source);

        project
    }

    pub(super) fn advice(&self, id: &str, source: &str, count: usize) {
        self.write("demo/src/lib.rs", source);

        let args = ["lint", "--rule", id, "demo/src/lib.rs"];
        let report = self.json(&args, 0);
        let findings = report["findings"].as_array().unwrap();

        assert_eq!(findings.len(), count, "{report}");
        assert!(findings.iter().all(|f| f["severity"] == "warning" && f["id"] == id));

        if count != 0 {
            self.run(&["lint", "--deny-warnings", "--rule", id, "demo/src/lib.rs"], 1);
        }
    }

    pub(super) fn assert_explanation(
        &self,
        command: &str,
        category: &str,
        name: &str,
        rule: &toml::Value,
    ) {
        let id = format!("{category}.{name}");
        let output = self.run(&["explain", &id], 0);

        for label in ["Command:", "Why:", "Example:", "Scope:", "Default severity:"] {
            assert!(output.contains(label), "{id} is missing {label}");
        }

        let (_, example) = output.split_once("Effective configuration:\n\n").unwrap();
        let table = toml::from_str::<toml::Table>(example).unwrap();

        assert_eq!(&table[command][category][name], rule, "{id}");

        self.write("tydi.toml", example);
        self.run(&["config", "validate"], 0);
    }

    pub(super) fn exercise_rule(
        &self,
        command: &str,
        category: &str,
        name: &str,
        rule: &toml::Value,
    ) {
        assert_eq!(rule["enabled"].as_bool(), Some(true), "{category}.{name}");

        let id = format!("{category}.{name}");
        let manifest = matches!(category, "dependencies" | "workspace");
        let file = if manifest { "demo/Cargo.toml" } else { "demo/src/lib.rs" };
        let clean = fs::read_to_string(self.0.path().join(file)).unwrap();
        let args = if command == "fmt" {
            vec!["fmt", "--check", "--rule", &id, file]
        } else {
            vec!["lint", "--rule", &id, file]
        };

        self.write("tydi.toml", POLICY);

        let report = self.json(&args, 0);

        assert_eq!(report["findings"], serde_json::json!([]), "{id}");

        if command == "fmt" {
            self.json(&["lint", "--rule", &id, "demo/src/lib.rs"], 2);
        } else {
            self.json(&["fmt", "--check", "--rule", &id, "demo/src/lib.rs"], 2);
        }

        assert_eq!(fs::read_to_string(self.0.path().join(file)).unwrap(), clean);

        let broken = if manifest { "[package" } else { "//! Demo\nfn broken( {\n" };

        self.write(file, broken);

        let report = self.json(&args, if manifest { 2 } else { 1 });

        assert_eq!(report["edits"], serde_json::json!([]));
        assert_eq!(report["applied"], serde_json::json!([]));
        assert_eq!(fs::read_to_string(self.0.path().join(file)).unwrap(), broken);
        assert!(
            report["findings"]
                .as_array()
                .unwrap()
                .iter()
                .all(|f| f["id"] == "source.invalid_syntax")
        );

        self.write(file, &clean);
        self.write("tydi.toml", &format!("{POLICY}{command}.{id}.enabled=false\n"));
        self.json(&args, 2);
        self.write("tydi.toml", &format!("{POLICY}{command}.{id}.fix=true\n"));

        let correctable = args[0] == "fmt";

        assert_eq!(rule.get("fix"), correctable.then_some(&toml::Value::Boolean(true)), "{id}");
        assert_eq!(rule.get("severity").is_some(), !correctable, "{id}");

        self.json(&args, if correctable { 0 } else { 2 });
    }

    pub(super) fn json(&self, args: &[&str], code: i32) -> Value {
        let mut flags = args.to_vec();

        flags.extend(["--message-format", "json"]);

        let output = self.run(&flags, code);
        let report: Value = serde_json::from_str(&output).unwrap();

        assert_eq!(report["exit_code"], code);

        if args[0] == "lint" || args.contains(&"--check") {
            assert_eq!(report["applied"], serde_json::json!([]));

            for finding in report["findings"].as_array().unwrap() {
                let file = self.0.path().join(finding["path"].as_str().unwrap());
                let text = fs::read_to_string(file).unwrap();
                let start = usize::try_from(finding["start"].as_u64().unwrap()).unwrap();
                let end = usize::try_from(finding["end"].as_u64().unwrap()).unwrap();
                let prefix = &text[..start];

                assert!(text.get(start..end).is_some(), "{finding}");
                assert_eq!(finding["line"], prefix.split('\n').count());
                assert_eq!(
                    finding["column"],
                    prefix.rsplit('\n').next().unwrap().chars().count() + 1
                );
            }
        }

        report
    }

    pub(super) fn rule(&self, id: &str, source: &str, count: usize) {
        self.write("demo/src/lib.rs", source);

        let report = self.json(&["lint", "--rule", id, "demo/src/lib.rs"], i32::from(count != 0));
        let findings = report["findings"].as_array().unwrap();

        assert_eq!(findings.len(), count, "{source}: {report}");
        assert!(findings.iter().all(|item| item["id"] == id && item["severity"] == "error"));
        assert_eq!(report["edits"], serde_json::json!([]));
        assert_eq!(fs::read_to_string(self.0.path().join("demo/src/lib.rs")).unwrap(), source);
    }

    pub(super) fn run(&self, args: &[&str], code: i32) -> String {
        let result = process::Command::new(env!("CARGO_BIN_EXE_tydi"))
            .current_dir(self.0.path())
            .args(args)
            .output()
            .unwrap();

        assert_eq!(result.status.code(), Some(code), "{args:?}: {result:?}");

        String::from_utf8(result.stdout).unwrap()
    }

    pub(super) fn write(&self, file: &str, text: &str) {
        fs::write(self.0.path().join(file), text).unwrap();
    }
}

#[rstest::fixture]
pub(crate) fn project(
    #[default("")] source: &str,
    #[default(Layout::Demo)] layout: Layout,
) -> ProjectFixture {
    let project = ProjectFixture::new(source);

    if matches!(layout, Layout::Demo) {
        return project;
    }

    project.write("Cargo.toml", "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.package]\nedition='2024'\n[workspace.lints.rust]\nunsafe_code='deny'\n[workspace.dependencies]\nprovider={path='provider'}\n");
    fs::create_dir_all(project.0.path().join("provider/src")).unwrap();
    project.write("provider/src/lib.rs", "//! Provider\n");
    project.write(
        "provider/Cargo.toml",
        "[package]\nname='provider'\nversion='0.1.0'\nedition.workspace=true\n[features]\nexport=[]\n",
    );

    match layout {
        Layout::Demo | Layout::Workspace => {}
        Layout::Features => {
            project.write("provider/Cargo.toml", "[package]\nname='provider'\nversion='0.1.0'\nedition.workspace=true\n[features]\ndefault=[]\nfull=['export']\nexport=[]\n");
            project.write("Cargo.toml", "[workspace]\nmembers=['demo','provider']\nresolver='3'\n[workspace.package]\nedition='2024'\n[workspace.dependencies.alias]\npackage='provider'\npath='provider'\n");
            project.write("demo/Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\nedition.workspace=true\n[dependencies.alias]\nworkspace=true\n");
        }
        Layout::InactiveAlias => {
            project.write("demo/Cargo.toml", INACTIVE);
            project.write("demo/src/main.rs", "//! Binary\nfn main() {}\n");
            project.write(
                "tydi.toml",
                "lint.dependencies.binary_dependency_in_library.settings.packages=['provider']\n",
            );
        }
    }

    project
}
