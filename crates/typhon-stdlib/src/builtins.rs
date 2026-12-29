//! Built-in functions and types for the Typhon language.

use std::fmt::Display;
use std::io::{self, Write as _};

/// Print a value to standard output.
///
/// ## Panics
///
/// Panics if writing to standard output fails.
pub fn print(value: &str) {
    writeln!(io::stdout(), "{value}")
        .unwrap_or_else(|error| panic!("failed printing to stdout: {error}"));
}

/// Convert a value to a string.
pub fn str<T: Display>(value: T) -> String {
    format!("{value}")
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::process::Command;

    use super::print;

    #[test]
    fn print_writes_to_stdout_with_newline() {
        if env::var_os("TYPHON_STDLIB_PRINT_CHILD").is_some() {
            print("stdlib stdout contract");

            return;
        }

        let output = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "builtins::tests::print_writes_to_stdout_with_newline",
                "--nocapture",
            ])
            .env("TYPHON_STDLIB_PRINT_CHILD", "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();

        assert!(output.status.success());
        assert!(stdout.contains("stdlib stdout contract\n"));
        assert_eq!(output.stderr, b"");
    }
}
