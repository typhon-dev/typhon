//! User-visible command output and interactive-shell behavior.

use std::fs;
use std::io::Write as _;
use std::process::{Command, Stdio};

fn assert_output(arguments: &[&str], expected: &str) {
    let directory = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(arguments)
        .current_dir(directory.path())
        .env_remove("RUST_LOG")
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();

    assert!(output.status.success(), "Command {arguments:?} failed: {:?}", output.stderr);
    assert_eq!(stdout, expected);
    assert_eq!(output.stderr, b"");
}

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
fn file_arguments_preserve_run_output() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("program.ty");

    fs::write(&file, "print(1)\n").unwrap();

    let path = file.to_str().unwrap();

    assert_output(
        &[path],
        &format!("File execution not yet implemented\nWould execute: {}\n", file.display()),
    );
    assert_output(
        &["run", path, "first", "second", "--verbose"],
        &format!(
            "Running file: {}\nArguments: [\"first\", \"second\"]\nFile size: 9 bytes\nFile execution not yet implemented\nWould execute: {}\n",
            file.display(),
            file.display(),
        ),
    );
}

#[test]
fn unfinished_commands_preserve_stdout_and_success() {
    assert_output(
        &["doc", "--open", "--no-deps", "--verbose"],
        "Generating documentation\nWill open in browser after building\nSkipping dependencies\nDocumentation generation not yet implemented\n",
    );
    assert_output(
        &["fmt", ".", "--check", "--verbose"],
        "Formatting files in: [\".\"]\nCheck mode: will not modify files\nFormat functionality not yet implemented\n",
    );
    assert_output(
        &["init", "sample", "--verbose"],
        "Initializing project: sample\nInit functionality not yet implemented\nWould initialize project: sample\n",
    );
    assert_output(
        &["lint", ".", "--fix", "--verbose"],
        "Linting files in: [\".\"]\nAuto-fix mode enabled\nLint functionality not yet implemented\n",
    );
    assert_output(
        &["new", "sample", "--template", "minimal", "--verbose"],
        "Creating new project: sample\nUsing template: minimal\nNew project functionality not yet implemented\nWould create project: sample\n",
    );
    assert_output(
        &["test", "sample", "--release", "--ignored", "--verbose"],
        "Running tests\nPattern: sample\nRelease mode: true\nInclude ignored: true\nTest functionality not yet implemented\n",
    );
    assert_output(
        &["watch", "check", "--verbose"],
        "Watch mode for command: check\nWatch functionality not yet implemented\nWould watch and run: check\n",
    );
}
