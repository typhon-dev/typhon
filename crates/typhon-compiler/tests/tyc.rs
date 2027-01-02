//! File, diagnostic and process contracts of the standalone compiler.

#[path = "fixtures/invocation.rs"]
pub mod fixtures;

use std::fs;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::process::Command;

use fixtures::{InvocationFixture, invocation};

#[rstest::rstest]
fn check_stops_before_lowering(#[with("module.ty", "x = 1\n")] invocation: InvocationFixture) {
    let output = invocation.run(&["module.ty", "--check"]);

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, b"");
    assert_eq!(output.stderr, b"");
    assert_eq!(fs::read_dir(invocation.root()).unwrap().count(), 1);
}

#[rstest::rstest]
#[case::plain(&["--check"], false)]
#[case::forced(&["--color", "always"], true)]
#[case::ir(&["--emit-llvm", "--color=never"], false)]
fn diagnostics_use_stderr(
    #[with("bad.ty", "def main() -> int:\n    return \"bad\"\n")] invocation: InvocationFixture,
    #[case] flags: &[&str],
    #[case] color: bool,
) {
    let output = invocation.command().arg("bad.ty").args(flags).output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert_eq!(output.stdout, b"");
    assert_eq!(stderr.contains("\x1b["), color);
    assert!(stderr.contains("bad.ty:2:"), "{stderr}");
    assert!(stderr.contains("error T2001"));
    assert!(stderr.contains("^^^^^"));
    assert!(stderr.contains("Return an int or change the return annotation."));
    assert!(stderr.contains("1 file"));
    assert_eq!(fs::read_dir(invocation.root()).unwrap().count(), 1);
}

#[rstest::rstest]
#[case::missing(&["unknown.ty"], "unknown.ty")]
#[case::directory(&["."], "file")]
#[case::check_directory(&["--check", "."], "file")]
#[case::ir_directory(&["--emit-llvm", "."], "file")]
#[case::source_alias(&["example.ty", "-o", "./example.ty"], "overwrite")]
#[case::ir_alias(&["example.ty", "--emit-llvm", "-o", "example.ty"], "overwrite")]
#[case::output_directory(&["example.ty", "--emit-llvm", "-o", "."], "regular file")]
fn failure_preserves_input(
    invocation: InvocationFixture,
    #[case] args: &[&str],
    #[case] message: &str,
) {
    let output = invocation.run(args);
    let stderr = String::from_utf8(output.stderr).unwrap();

    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert_eq!(output.stdout, b"");
    assert!(stderr.contains(message), "{stderr}");
    assert_eq!(
        fs::read_to_string(invocation.root().join("example.ty")).unwrap(),
        include_str!("fixtures/data/main.ty")
    );
    assert_eq!(fs::read_dir(invocation.root()).unwrap().count(), 1);
}

#[rstest::rstest]
#[case::no_input(&[])]
#[case::two_files(&["example.ty", "extra.ty"])]
#[case::module(&["-m", "example"])]
#[case::both_modes(&["--check", "--emit-llvm", "example.ty"])]
#[case::check_file(&["--check", "example.ty", "-o", "app"])]
#[case::check_dir(&["--check", "example.ty", "--out-dir", "dist"])]
#[case::two_destinations(&["example.ty", "-o", "app", "--out-dir", "dist"])]
fn invalid_usage_writes_nothing(invocation: InvocationFixture, #[case] args: &[&str]) {
    let output = invocation.run(args);

    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(output.stdout, b"");
    assert!(String::from_utf8(output.stderr).unwrap().contains("Usage:"));
    assert_eq!(fs::read_dir(invocation.root()).unwrap().count(), 1);
}

#[rstest::rstest]
#[case::working_directory(&[], "example.test.ll")]
#[case::custom_directory(&["--out-dir", "nested dir/ir"], "nested dir/ir/example.test.ll")]
#[case::exact(&["-o", "custom name"], "custom name")]
fn ir_without_entry(
    #[with("src/example.test.ty", include_str!("fixtures/data/func.ty"))]
    invocation: InvocationFixture,
    #[case] flags: &[&str],
    #[case] destination: &str,
) {
    let output = invocation
        .command()
        .args(["--emit-llvm", "src/example.test.ty"])
        .args(flags)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, b"");
    assert_eq!(output.stderr, b"");

    let ir = fs::read_to_string(invocation.root().join(destination)).unwrap();

    assert!(ir.contains("define i64 @func("), "{ir}");
    assert!(!invocation.root().join("example.test").exists());
    assert_eq!(fs::read_dir(invocation.root()).unwrap().count(), 2);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[rstest::rstest]
#[case::default_name(include_str!("fixtures/data/main.ty"), &[], "example")]
#[case::arithmetic(include_str!("fixtures/data/integer_locals.ty"), &[], "example")]
#[case::conditional(include_str!("fixtures/data/conditional_locals.ty"), &[], "example")]
#[case::exact(include_str!("fixtures/data/main.ty"), &["-o", "app"], "app")]
#[case::directory(include_str!("fixtures/data/main.ty"), &["--out-dir", "dist"], "dist/example")]
fn native_build_does_not_run_program(
    #[case] source: &str,
    #[with("example.ty", source)] invocation: InvocationFixture,
    #[case] flags: &[&str],
    #[case] destination: &str,
) {
    let build = invocation.command().arg("example.ty").args(flags).output().unwrap();

    assert_eq!(build.status.code(), Some(0), "{build:?}");
    assert_eq!(build.stdout, b"");
    assert_eq!(build.stderr, b"");
    assert_eq!(fs::read_to_string(invocation.root().join("example.ty")).unwrap(), source);

    let binary = invocation.root().join(destination);
    let run = Command::new(&binary).current_dir(invocation.root()).env_clear().output().unwrap();

    assert_eq!(run.status.code(), Some(42));
    assert_eq!(run.stdout, b"");
    assert_eq!(run.stderr, b"");
    assert_eq!(fs::read_dir(invocation.root()).unwrap().count(), 2);

    if let Some(dir) = binary.parent().filter(|dir| *dir != invocation.root()) {
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[rstest::rstest]
#[case::taken_overflow(
    "def main() -> int:\n    x = 1\n    if x:\n        return 9223372036854775807 + 1\n    return 42\n",
    "T5000"
)]
#[case::overflow("def main() -> int:\n    return 9223372036854775807 + 1 - 1\n", "T5000")]
#[case::linker(include_str!("fixtures/data/main.ty"), "Failed to link")]
#[case::frontend("def main() -> int:\n    return missing\n", "T2002")]
fn prior_artifact_survives_failure(
    #[case] source: &str,
    #[case] message: &str,
    #[with("example.ty", source)] invocation: InvocationFixture,
) {
    let app = invocation.root().join("app");

    fs::write(&app, "previous").unwrap();

    let output = invocation
        .command()
        .args(["example.ty", "-o", "app"])
        .env("PATH", invocation.root())
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8(output.stderr).unwrap().contains(message));
    assert_eq!(fs::read_to_string(invocation.root().join("example.ty")).unwrap(), source);
    assert_eq!(fs::read_to_string(app).unwrap(), "previous");
    assert_eq!(fs::read_dir(invocation.root()).unwrap().count(), 2);
}

#[cfg(unix)]
#[rstest::rstest]
fn symlink_to_input_is_not_replaced(invocation: InvocationFixture) {
    let output = invocation.root().join("alias.ll");

    unix_fs::symlink("example.ty", &output).unwrap();

    let result = invocation.run(&["--emit-llvm", "example.ty", "-o", "alias.ll"]);

    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8(result.stderr).unwrap().contains("overwrite"));
    assert!(output.is_symlink());
    assert_eq!(fs::read_to_string(output).unwrap(), include_str!("fixtures/data/main.ty"));
}

#[rstest::rstest]
fn version_uses_the_binary_name(invocation: InvocationFixture) {
    let output = invocation.run(&["--version"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!("tyc ", env!("CARGO_PKG_VERSION"), "\n")
    );
    assert_eq!(output.stderr, b"");
}
