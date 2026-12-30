//! User-visible command output and interactive-shell behavior.

use std::fs;
use std::io::Write as _;
use std::process::{Command, Stdio};

#[test]
fn default_command_preserves_repl_output_and_history() {
    let directory = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .arg("--verbose")
        .env_remove("RUST_LOG")
        .current_dir(directory.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child.stdin.take().unwrap().write_all(b"help\nquit\n").unwrap();

    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let history = fs::read_to_string(directory.path().join("typhon_history.txt")).unwrap();

    assert!(output.status.success());
    assert!(stdout.starts_with("Starting Typhon REPL...\nTyphon REPL v"));
    assert!(stdout.contains("Type 'help' for a list of commands\n"));
    assert!(stdout.contains("Evaluating: help\n"), "{stdout:?}");
    assert!(stdout.contains("Not yet implemented. Received: help\n"), "{stdout:?}");
    assert!(stdout.contains("Goodbye!\n"), "{stdout:?}");
    assert!(history.contains("help\nquit\n"));
    assert_eq!(output.stderr, b"");
}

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
    #[case] arguments: &[&str],
    #[case] expected_stdout: &str,
    #[case] command: &str,
) {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("program.ty");

    fs::write(&file, "print(1)\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(arguments)
        .current_dir(directory.path())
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
    assert_eq!(fs::read_to_string(file).unwrap(), "print(1)\n");
    assert!(!directory.path().join("sample").exists());
}
