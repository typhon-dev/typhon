//! User-visible command output and interactive-shell behavior.

#[path = "fixtures/project.rs"]
pub mod fixtures;

use std::fs;
use std::io::Write as _;
use std::process::{Command, Stdio};

use fixtures::{ProjectFixture, project};

#[test]
fn help_only_advertises_available_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_typhon")).arg("--help").output().unwrap();
    let help = String::from_utf8(output.stdout).unwrap();
    let commands = help.split_once("Commands:").unwrap().1.split_once("Options:").unwrap().0;
    let names: Vec<_> =
        commands.lines().filter_map(|line| line.split_whitespace().next()).collect();

    assert!(output.status.success());
    assert_eq!(names, ["build", "check", "version", "help"]);
    assert!(!help.contains("[FILE]"));
    assert_eq!(output.stderr, b"");
}

#[rstest::rstest]
#[case::check(&["check", "answer.ty"], None)]
#[case::default_build(&["build", "answer.ty"], Some("answer"))]
#[case::explicit_ir(&["build", "--emit-llvm", "answer.ty"], Some("answer.ll"))]
#[case::custom_output(&["build", "-o", "result with spaces.ll", "answer.ty"], Some("result with spaces.ll"))]
fn commands_honor_output_selection(
    #[with("answer.ty")] project: ProjectFixture,
    #[case] args: &[&str],
    #[case] expected: Option<&str>,
) {
    let source = "def answer() -> int:\n    return 42\n";

    fs::write(&project.input, source).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(args)
        .current_dir(project.directory.path())
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(project.input).unwrap(), source);
    assert_eq!(
        fs::read_dir(project.directory.path()).unwrap().count(),
        1 + usize::from(expected.is_some())
    );

    if let Some(name) = expected {
        let ir = fs::read_to_string(project.directory.path().join(name)).unwrap();

        assert!(ir.contains("@answer("));
    }
}

#[rstest::rstest]
#[case::syntax("def bad() -> int:\n    return (\n", "parsing")]
#[case::unknown_name(
    "def bad() -> int:\n    return missing\n",
    "bad.ty:2:12: analysis error: Undefined name"
)]
#[case::wrong_type(
    "def bad() -> int:\n    return \"bad\"\n",
    "bad.ty:2:12: analysis error: Return type mismatch"
)]
fn commands_reject_invalid_source(
    #[with("bad.ty")] project: ProjectFixture,
    #[case] source: &str,
    #[case] message: &str,
    #[values("build", "check")] command: &str,
) {
    fs::write(&project.input, source).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args([command, "bad.ty"])
        .current_dir(project.directory.path())
        .env("RUST_LOG", "off")
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(message), "{stderr}");
    assert!(stderr.contains("bad.ty:"), "{stderr}");
    assert_eq!(fs::read_to_string(&project.input).unwrap(), source);
    assert_eq!(fs::read_dir(project.directory.path()).unwrap().count(), 1);
}

#[rstest::rstest]
fn default_command_preserves_repl_output_and_history(project: ProjectFixture) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .arg("--verbose")
        .env_remove("RUST_LOG")
        .current_dir(project.directory.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child.stdin.take().unwrap().write_all(b"help\nquit\n").unwrap();

    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let history = fs::read_to_string(project.directory.path().join("typhon_history.txt")).unwrap();

    assert!(output.status.success());
    assert!(stdout.starts_with("Starting Typhon REPL...\nTyphon REPL v"));
    assert!(stdout.contains("Type 'help' for a list of commands\n"));
    assert!(stdout.contains("Evaluating: help\n"), "{stdout:?}");
    assert!(stdout.contains("Not yet implemented. Received: help\n"), "{stdout:?}");
    assert!(stdout.contains("Goodbye!\n"), "{stdout:?}");
    assert!(history.contains("help\nquit\n"));
    assert_eq!(output.stderr, b"");
}

#[rstest::rstest]
#[case::prior_output("def bad() -> int:\n    return \"bad\"\n", "bad.ll", "analysis error")]
#[case::unsupported_top_level("x = 1\n", "bad.ll", "lowering error")]
#[case::source_alias(
    "def answer() -> int:\n    return 42\n",
    "./bad.ty",
    "would overwrite the input"
)]
#[case::missing_parent(
    "def answer() -> int:\n    return 42\n",
    "missing/out.ll",
    "Failed to create output"
)]
#[case::directory_destination(
    "def answer() -> int:\n    return 42\n",
    ".",
    "Failed to write output file"
)]
fn failed_build_preserves_files(
    #[with("bad.ty")] project: ProjectFixture,
    #[case] source: &str,
    #[case] destination: &str,
    #[case] message: &str,
) {
    let output = project.directory.path().join("bad.ll");

    fs::write(&project.input, source).unwrap();
    fs::write(&output, "previous").unwrap();

    let result = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(["build", "--emit-llvm", "-o", destination, "bad.ty"])
        .current_dir(project.directory.path())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&result.stderr);

    assert_eq!(result.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(message), "{stderr}");
    assert_eq!(fs::read_to_string(project.input).unwrap(), source);
    assert_eq!(fs::read_to_string(output).unwrap(), "previous");
    assert_eq!(fs::read_dir(project.directory.path()).unwrap().count(), 2);
}

#[rstest::rstest]
#[case::documentation(&["doc", "--open", "--no-deps", "--verbose"], "Generating documentation\nWill open in browser after building\nSkipping dependencies\n", "doc")]
#[case::format_check(&["fmt", ".", "--check", "--verbose"], "Formatting files in: [\".\"]\nCheck mode: will not modify files\n", "fmt")]
#[case::initialize(&["init", "sample", "--verbose"], "Initializing project: sample\n", "init")]
#[case::lint_fix(&["lint", ".", "--fix", "--verbose"], "Linting files in: [\".\"]\nAuto-fix mode enabled\n", "lint")]
#[case::new_project(&["new", "sample", "--template", "minimal", "--verbose"], "Creating new project: sample\nUsing template: minimal\n", "new")]
#[case::positional_file(&["program.ty"], "", "run")]
#[case::run_arguments(&["run", "program.ty", "first", "second", "--verbose"], "Running file: program.ty\nArguments: [\"first\", \"second\"]\nFile size: 9 bytes\n", "run")]
#[case::test_options(&["test", "sample", "--release", "--ignored", "--verbose"], "Running tests\nPattern: sample\nRelease mode: true\nInclude ignored: true\n", "test")]
#[case::watch_check(&["watch", "check", "--verbose"], "Watch mode for command: check\n", "watch")]
fn unfinished_commands_report_failure(
    project: ProjectFixture,
    #[case] arguments: &[&str],
    #[case] expected_stdout: &str,
    #[case] command: &str,
) {
    fs::write(&project.input, "print(1)\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(arguments)
        .current_dir(project.directory.path())
        .env_remove("RUST_LOG")
        .env_remove("RUST_BACKTRACE")
        .env_remove("RUST_LIB_BACKTRACE")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, expected_stdout.as_bytes());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        format!("Error: `typhon {command}` is not implemented\n")
    );
    assert_eq!(fs::read_to_string(project.input).unwrap(), "print(1)\n");
    assert!(!project.directory.path().join("sample").exists());
}
