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
#[case::release_ir(&["build", "--release", "--emit-llvm", "answer.ty"], Some("target/release/answer.ll"))]
#[case::ir_directory(&["build", "--emit-llvm", "--out-dir", "nested dir/ir", "answer.ty"], Some("nested dir/ir/answer.ll"))]
#[case::explicit_ir(&["build", "--emit-llvm", "answer.ty"], Some("target/debug/answer.ll"))]
#[case::custom_output(&["build", "--emit-llvm", "-o", "result with spaces.ll", "answer.ty"], Some("result with spaces.ll"))]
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
#[case::syntax("def bad() -> int:\n    return (\n", "error T1000")]
#[case::dedent("if x:\n    pass\n  pass\n", "bad.ty:3:1  error T1002\nInconsistent indentation")]
#[case::unknown_name(
    "def bad() -> int:\n    return missing\n",
    "bad.ty:2:12  error T2002\nUndefined name"
)]
#[case::wrong_type(
    "def bad() -> int:\n    return \"bad\"\n",
    "bad.ty:2:12  error T2001\nReturn type mismatch: expected int, found str"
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
    assert!(!stderr.contains('\x1b'), "{stderr}");
    assert!(!stderr.contains("Error:"), "{stderr}");
    assert!(stderr.ends_with("1 error in 1 file\n"), "{stderr}");
    assert_eq!(output.stdout, b"");
    assert_eq!(fs::read_to_string(&project.input).unwrap(), source);
    assert_eq!(fs::read_dir(project.directory.path()).unwrap().count(), 1);
}

#[rstest::rstest]
#[case::redirected(&["check", "program.ty"], false)]
#[case::automatic(&["build", "--color", "auto", "program.ty"], false)]
#[case::plain(&["--color=never", "check", "program.ty"], false)]
#[case::forced(&["build", "program.ty", "--color", "always"], true)]
fn compiler_color_policy(project: ProjectFixture, #[case] args: &[&str], #[case] color: bool) {
    fs::write(&project.input, "def bad() -> int:\n    return \"bad\"\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(args)
        .current_dir(project.directory.path())
        .env("NO_COLOR", "1")
        .env("RUST_LOG", "off")
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert_eq!(stderr.contains("\x1b["), color, "{stderr:?}");
    assert!(stderr.contains("error T2001"));
    assert!(stderr.contains("expected int, found str"));
    assert!(stderr.contains("^^^^^"));
    assert!(stderr.contains("Return an int or change the return annotation."));
    assert_eq!(output.stdout, b"");
}

#[rstest::rstest]
fn context_for_ambiguous_indentation(project: ProjectFixture) {
    fs::write(&project.input, "if x:\n\tpass\n        pass\nz = 2\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(["check", "program.ty"])
        .current_dir(project.directory.path())
        .env("RUST_LOG", "off")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        concat!(
            "program.ty:3:1  error T1001\n",
            "Tabs and spaces disagree on the block depth\n\n",
            "  2   →       pass  1 tab\n",
            "  3   ········pass  8 spaces\n\n",
            "  fix  Use consistent indentation throughout the block.\n\n",
            "1 error in 1 file\n",
        )
    );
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
fn directory_summary_counts_failing_files(project: ProjectFixture) {
    let root = project.directory.path();

    fs::write(&project.input, "def bad() -> int:\n    return missing\n").unwrap();
    fs::write(root.join("second.ty"), "def bad() -> int:\n    return \"bad\"\n").unwrap();
    fs::write(root.join("valid.ty"), "def good() -> int:\n    return 1\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(["check", "--all", "."])
        .current_dir(root)
        .env("RUST_LOG", "off")
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr.contains("error T2002"), "{stderr}");
    assert!(stderr.contains("error T2001"), "{stderr}");
    assert!(stderr.ends_with("2 errors in 2 files\n"), "{stderr}");
    assert!(!stderr.contains("Type checking failed"));
}

#[rstest::rstest]
#[case::prior_output("def bad() -> int:\n    return \"bad\"\n", "bad.ll", "error T2001")]
#[case::unsupported_top_level("x = 1\n", "bad.ll", "error T3000")]
#[case::source_alias(
    "def answer() -> int:\n    return 42\n",
    "./bad.ty",
    "would overwrite the input"
)]
#[case::blocked_parent(
    "def answer() -> int:\n    return 42\n",
    "bad.ll/out.ll",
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

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[rstest::rstest]
#[case::default_profile(&[], "target/debug/example", "int:\n    return 42", 42)]
#[case::addition(&[], "target/debug/example", "int:\n    return 1 + 2", 3)]
#[case::locals(&[], "target/debug/example", "int:\n    x: int = 40\n    y: int = 5\n    x = x + y\n    return x - 3", 42)]
#[case::negate_local(&["-O3"], "target/debug/example", "int:\n    x = 2 - 44\n    return -x", 42)]
#[case::conditional(
    &[],
    "target/debug/example",
    "int:\n    x: int = 40\n    if x < 42:\n        x = x + 2\n    else:\n        x = 1\n    return x",
    42
)]
#[case::false_join(
    &["-O3"],
    "target/debug/example",
    "int:\n    x = 0\n    if x:\n        x = 1\n    else:\n        x = 40\n    return x + 2",
    42
)]
#[case::early_return(
    &["-O2"],
    "target/debug/example",
    "int:\n    x = -2\n    if x == 0:\n        return 1\n    elif x < 0:\n        return 42\n    return 2",
    42
)]
#[case::nested_bool(
    &["-O1"],
    "target/debug/example",
    "int:\n    x = -3\n    ok: bool = x <= -3\n    if ok:\n        if x:\n            return 42\n    return 1",
    42
)]
#[case::wide_truth(
    &[], "target/debug/example", "int:\n    x = 4294967296\n    if x:\n        return 7\n    return 0", 7
)]
#[case::skip_and(
    &[], "target/debug/example",
    "int:\n    x = 0\n    if x and 9223372036854775807 + 1:\n        return 1\n    return 42", 42
)]
#[case::skip_or(
    &["-O3"], "target/debug/example",
    "int:\n    x = 3\n    if x >= 3 or 9223372036854775807 + 1:\n        return 42\n    return 1", 42
)]
#[case::low_byte(&["-O2"], "target/debug/example", "int:\n    return 257", 1)]
#[case::release(&["--release", "-O3"], "target/release/example", "int:\n    return 7", 7)]
#[case::exact(&["-o", "my app"], "my app", "int:\n    return 0", 0)]
#[case::directory(&["--out-dir", "my builds"], "my builds/example", "int:\n    return -1", 255)]
#[case::explicit_none(&[], "target/debug/example", "None:\n    return None", 0)]
#[case::bare_return(&[], "target/debug/example", "None:\n    return", 0)]
#[case::fallthrough(&["-O3"], "target/debug/example", "None:\n    pass", 0)]
fn native_build_runs_without_intermediates(
    #[with("example.ty")] project: ProjectFixture,
    #[case] flags: &[&str],
    #[case] destination: &str,
    #[case] entry: &str,
    #[case] status: i32,
) {
    let source = format!("def main() -> {entry}\n");

    fs::write(&project.input, &source).unwrap();

    let build = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(["build", "example.ty"])
        .args(flags)
        .current_dir(project.directory.path())
        .output()
        .unwrap();

    assert_eq!(build.status.code(), Some(0), "{build:?}");
    assert_eq!(build.stdout, b"");
    assert_eq!(build.stderr, b"");

    let binary = project.directory.path().join(destination);
    let run = Command::new(&binary).current_dir(project.directory.path()).output().unwrap();

    assert_eq!(run.status.code(), Some(status));
    assert_eq!(run.stdout, b"");
    assert_eq!(run.stderr, b"");
    assert_eq!(fs::read_to_string(project.input).unwrap(), source);
    assert_eq!(fs::read_dir(project.directory.path()).unwrap().count(), 2);

    for directory in
        binary.parent().unwrap().ancestors().take_while(|path| *path != project.directory.path())
    {
        assert_eq!(fs::read_dir(directory).unwrap().count(), 1);
    }
}

#[rstest::rstest]
#[case::implicit_package(&[])]
#[case::directory(&["."])]
#[case::module(&["-m", "program"])]
#[case::primary(&["__main__.ty"])]
#[case::initializer(&["__init__.ty"])]
fn native_build_requires_ordinary_file(project: ProjectFixture, #[case] args: &[&str]) {
    for name in ["program.ty", "__main__.ty", "__init__.ty"] {
        fs::write(project.directory.path().join(name), "def main() -> int:\n    return 42\n")
            .unwrap();
    }

    let build = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .arg("build")
        .args(args)
        .current_dir(project.directory.path())
        .output()
        .unwrap();

    assert_eq!(build.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&build.stderr).contains("explicit ordinary .ty file"));
    assert_eq!(fs::read_dir(project.directory.path()).unwrap().count(), 3);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[rstest::rstest]
#[case::missing_linker(&["--output", "app"], "Failed to link")]
#[case::source_alias(&["-o", "./program.ty"], "would overwrite the input")]
#[case::conflicting_outputs(&["-o", "app", "--out-dir", "dir"], "cannot be used")]
#[case::invalid_level(&["-O4"], "invalid value")]
fn native_failure_preserves_files(
    project: ProjectFixture,
    #[case] flags: &[&str],
    #[case] message: &str,
) {
    let source = "def main() -> int:\n    return 42\n";

    fs::write(&project.input, source).unwrap();
    fs::write(project.directory.path().join("app"), "previous").unwrap();

    let build = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(["build", "program.ty"])
        .args(flags)
        .env("PATH", project.directory.path())
        .current_dir(project.directory.path())
        .output()
        .unwrap();

    assert!(!build.status.success());
    assert!(String::from_utf8_lossy(&build.stderr).contains(message), "{build:?}");
    assert_eq!(fs::read_to_string(project.input).unwrap(), source);
    assert_eq!(fs::read_to_string(project.directory.path().join("app")).unwrap(), "previous");
    assert_eq!(fs::read_dir(project.directory.path()).unwrap().count(), 2);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[rstest::rstest]
fn source_relative_output_preserves_dotted_stem(project: ProjectFixture) {
    let root = project.directory.path();
    let source = root.join("source dir/example.test.ty");

    fs::create_dir(root.join("source dir")).unwrap();
    fs::write(&source, "def other() -> int:\n    return 7\n\ndef main() -> int:\n    return 42\n")
        .unwrap();

    let build = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(["build", "source dir/example.test.ty"])
        .current_dir(root)
        .output()
        .unwrap();

    assert!(build.status.success(), "{build:?}");

    let binary = root.join("source dir/target/debug/example.test");
    let run = Command::new(binary).env_clear().output().unwrap();

    assert_eq!(run.status.code(), Some(42));
    assert_eq!(run.stdout, b"");
    assert_eq!(run.stderr, b"");
    assert!(!root.join("target").exists());
}

#[rstest::rstest]
#[case::library("def answer() -> int:\n    return 42\n")]
#[case::multiply("def main() -> int:\n    return 1 * 2\n")]
#[case::overflow("def main() -> int:\n    return 9223372036854775807 + 1 - 1\n")]
fn unsupported_native_program_never_falls_back_to_ir(
    project: ProjectFixture,
    #[case] source: &str,
) {
    fs::write(&project.input, source).unwrap();

    let build = Command::new(env!("CARGO_BIN_EXE_typhon"))
        .args(["build", "program.ty"])
        .current_dir(project.directory.path())
        .output()
        .unwrap();

    assert_eq!(build.status.code(), Some(1), "{build:?}");
    assert_ne!(build.stderr, b"");
    assert_eq!(fs::read_to_string(project.input).unwrap(), source);
    assert_eq!(fs::read_dir(project.directory.path()).unwrap().count(), 1);
}
