//! Select one input and one compilation mode without project discovery.

use std::io::{self, Error, IsTerminal as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

use clap::{ColorChoice, Parser};
use typhon_compiler::diagnostics::Diagnostics;
use typhon_compiler::output;
use typhon_compiler::pipeline::{Request, Target};

/// Compile one Typhon source file to a native executable.
#[derive(Debug, Parser)]
#[command(name = "tyc", version)]
struct Cli {
    /// Check syntax and types without generating an artifact
    #[arg(long, conflicts_with_all = ["emit_llvm", "output", "out_dir"])]
    check: bool,
    /// Color compiler diagnostics on stderr
    #[arg(long, value_enum, default_value_t)]
    color: ColorChoice,
    /// Emit verified LLVM IR instead of a native executable
    #[arg(long)]
    emit_llvm: bool,
    /// The .ty source file to compile
    input: PathBuf,
    /// Write to DIR instead of the working directory
    #[arg(long, value_name = "DIR", conflicts_with = "output")]
    out_dir: Option<PathBuf>,
    /// Write to this exact path instead of deriving the name from the input
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,
}

impl Cli {
    fn color_enabled(&self) -> bool {
        match self.color {
            ColorChoice::Always => true,
            ColorChoice::Auto => {
                io::stderr().is_terminal()
                    && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
                    && env::var_os("TERM").is_none_or(|value| value != "dumb")
            }
            ColorChoice::Never => false,
        }
    }

    fn execute(self) -> io::Result<ExitCode> {
        let path = &self.input;

        if path.extension().is_none_or(|extension| extension != "ty") || !path.is_file() {
            return Err(Error::other(format!("Expected one .ty source file: {}", path.display())));
        }

        let source = fs::read_to_string(path).map_err(|error| {
            Error::new(
                error.kind(),
                format!("Failed to read input file: {}: {error}", path.display()),
            )
        })?;
        let target = if self.check {
            Target::Check
        } else if self.emit_llvm {
            Target::LlvmIr { opt_level: 0 }
        } else {
            Target::Native { opt_level: 0 }
        };
        let request = Request { path, source: &source, target };
        let compilation = match request.compile() {
            Ok(result) => result,
            Err(errors) => {
                let diagnostics = Diagnostics::new(self.color_enabled());
                let mut stderr = io::stderr().lock();

                diagnostics.report(&mut stderr, path, &source, &errors)?;
                diagnostics.summary(&mut stderr, errors.len(), 1)?;

                return Ok(ExitCode::FAILURE);
            }
        };

        if self.check {
            return Ok(ExitCode::SUCCESS);
        }

        let destination = self.output.unwrap_or_else(|| {
            let directory = self.out_dir.as_deref().unwrap_or_else(|| Path::new("."));
            let extension = if self.emit_llvm { "ll" } else { "" };

            directory.join(path.file_name().unwrap_or_default()).with_extension(extension)
        });

        output::publish(&request, &compilation.artifact, &destination)?;

        Ok(ExitCode::SUCCESS)
    }
}

/// Run the direct compiler and return its status, never the program’s status.
fn main() -> ExitCode {
    match Cli::parse().execute() {
        Ok(status) => status,
        Err(error) => {
            drop(writeln!(io::stderr().lock(), "error: {error}"));

            ExitCode::FAILURE
        }
    }
}
