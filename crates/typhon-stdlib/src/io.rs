//! Input/Output functionality for the Typhon language.

use std::fs::File;
use std::io::{self, Error as IoError, Read, Write};

/// Read a line of text from standard input.
///
/// ## Errors
///
/// Returns an I/O error if flushing the prompt or reading standard input fails.
///
/// ## Panics
///
/// Panics if writing a nonempty prompt to standard output fails.
pub fn input(prompt: &str) -> Result<String, IoError> {
    if !prompt.is_empty() {
        write!(io::stdout(), "{prompt}")
            .unwrap_or_else(|error| panic!("failed printing to stdout: {error}"));
        io::stdout().flush()?;
    }

    let mut line = String::new();
    let _ = io::stdin().read_line(&mut line)?;

    // Trim the trailing newline
    if line.ends_with('\n') {
        let _ = line.pop();

        if line.ends_with('\r') {
            let _ = line.pop();
        }
    }

    Ok(line)
}

/// Read the contents of a file as a string.
///
/// ## Errors
///
/// Returns an I/O error if opening or reading the file fails, including invalid UTF-8.
pub fn read_file(path: &str) -> Result<String, IoError> {
    let mut file = File::open(path)?;
    let mut content = String::new();
    let _ = file.read_to_string(&mut content)?;

    Ok(content)
}

/// Write a string to a file.
///
/// ## Errors
///
/// Returns an I/O error if creating or writing the file fails.
pub fn write_file(path: &str, content: &str) -> Result<(), IoError> {
    let mut file = File::create(path)?;

    file.write_all(content.as_bytes())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    use super::input;

    #[test]
    fn input_writes_prompt_and_trims_crlf() {
        if env::var_os("TYPHON_STDLIB_INPUT_CHILD").is_some() {
            assert_eq!(input("stdlib input prompt: ").unwrap(), "input value");

            return;
        }

        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "io::tests::input_writes_prompt_and_trims_crlf", "--nocapture"])
            .env("TYPHON_STDLIB_INPUT_CHILD", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();

        child.stdin.take().unwrap().write_all(b"input value\r\n").unwrap();

        let output = child.wait_with_output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();

        assert!(output.status.success());
        assert!(stdout.contains("stdlib input prompt: "));
        assert_eq!(output.stderr, b"");
    }
}
