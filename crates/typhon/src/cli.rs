//! Typhon CLI
//!
//! Command-line interface for the Typhon programming language.

use std::env;
use std::io::{self, IsTerminal as _};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{ColorChoice, Parser, Subcommand};
use env_logger::WriteStyle;

use crate::commands;

#[derive(Subcommand, Debug)]
enum Command {
    /// Build a native executable from an ordinary .ty file or emit LLVM IR
    Build {
        /// Input file or directory to build
        #[clap(value_parser)]
        input: Option<PathBuf>,
        /// Output file
        #[clap(short, long, value_parser)]
        output: Option<PathBuf>,
        /// Place the generated file in DIR instead of target/debug or target/release
        #[clap(long, value_name = "DIR", conflicts_with = "output")]
        out_dir: Option<PathBuf>,
        /// Emit LLVM IR instead of a native executable
        #[clap(long)]
        emit_llvm: bool,
        /// Optimization level (0-3)
        #[clap(short = 'O', long, default_value = "0", value_parser = clap::value_parser!(u8).range(0..=3))]
        opt_level: u8,
        /// Select the release output directory without changing the optimization level
        #[clap(short, long)]
        release: bool,
    },

    /// Type check a Typhon project or file without building
    Check {
        /// Input file or directory to check
        #[clap(value_parser)]
        input: Option<PathBuf>,
        /// Check all files in workspace
        #[clap(long)]
        all: bool,
    },

    /// Generate documentation
    #[clap(hide = true)]
    Doc {
        /// Open documentation in browser after building
        #[clap(long)]
        open: bool,
        /// Generate docs without dependencies
        #[clap(long)]
        no_deps: bool,
    },

    /// Format Typhon source files
    #[clap(hide = true)]
    Fmt {
        /// Files or directories to format
        #[clap(value_parser)]
        paths: Vec<PathBuf>,
        /// Check if files are formatted without modifying
        #[clap(long)]
        check: bool,
    },

    /// Initialize a new Typhon project in the current directory
    #[clap(hide = true)]
    Init {
        /// Name of the project (defaults to directory name)
        #[clap(value_parser)]
        name: Option<String>,
    },

    /// Lint Typhon source files
    #[clap(hide = true)]
    Lint {
        /// Files or directories to lint
        #[clap(value_parser)]
        paths: Vec<PathBuf>,
        /// Automatically fix issues where possible
        #[clap(long)]
        fix: bool,
    },

    /// Create a new Typhon project
    #[clap(hide = true)]
    New {
        /// Name of the project
        #[clap(value_parser)]
        name: String,
        /// Template to use
        #[clap(short, long, value_parser)]
        template: Option<String>,
    },

    /// Run a Typhon file
    #[clap(hide = true)]
    Run {
        /// Input file to run
        #[clap(value_parser)]
        file: PathBuf,
        /// Arguments to pass to the program
        #[clap(value_parser)]
        args: Vec<String>,
    },

    /// Run tests
    #[clap(hide = true)]
    Test {
        /// Test name or pattern to run
        #[clap(value_parser)]
        pattern: Option<String>,
        /// Run tests in release mode
        #[clap(short, long)]
        release: bool,
        /// Run ignored tests
        #[clap(long)]
        ignored: bool,
    },

    /// Show version information
    Version {
        /// Show detailed version information
        #[clap(short, long)]
        detailed: bool,
    },

    /// Watch for changes and rebuild
    #[clap(hide = true)]
    Watch {
        /// Command to run on changes (build, test, check)
        #[clap(value_parser, default_value = "build")]
        command: String,
    },
}

/// The Typhon programming language compiler and toolchain
#[derive(Parser, Debug)]
#[clap(
    name = "typhon",
    version,
    about = "The Typhon programming language compiler and toolchain",
    long_about = None
)]
struct Cli {
    /// Color compiler diagnostics on stderr
    #[clap(long, global = true, value_enum, default_value_t)]
    color: ColorChoice,
    /// Subcommand to execute (defaults to REPL if none provided)
    #[clap(subcommand)]
    command: Option<Command>,
    /// Input file to run (alternative to using 'run' subcommand)
    #[clap(value_parser, hide = true)]
    file: Option<PathBuf>,
    /// Module path in dotted syntax (e.g., path.to.module)
    #[clap(short, long, global = true)]
    module: Option<String>,
    /// Show verbose output
    #[clap(short, long, global = true)]
    verbose: bool,
}

fn execute_command(
    command: Command,
    verbose: bool,
    module: Option<&str>,
    color: bool,
) -> Result<ExitCode> {
    match command {
        Command::Build { input, output, out_dir, emit_llvm, opt_level, release } => {
            return commands::build(
                input, output, out_dir, emit_llvm, opt_level, release, module, color,
            );
        }
        Command::Check { input, all } => return commands::check(input, all, verbose, color),
        Command::Doc { open, no_deps } => commands::doc(open, no_deps, verbose),
        Command::Fmt { paths, check } => commands::fmt(paths, check, verbose),
        Command::Init { name } => commands::init(name, verbose),
        Command::Lint { paths, fix } => commands::lint(paths, fix, verbose),
        Command::New { name, template } => commands::new(&name, template.as_deref(), verbose),
        Command::Run { file, args } => commands::run(&file, &args, verbose),
        Command::Test { pattern, release, ignored } => {
            commands::test(pattern.as_deref(), release, ignored, verbose)
        }
        Command::Version { detailed } => {
            commands::version(detailed);

            Ok(())
        }
        Command::Watch { command } => commands::watch(&command, verbose),
    }?;

    Ok(ExitCode::SUCCESS)
}

/// Runs the selected CLI command.
///
/// ## Errors
///
/// Returns command failures or an error if both a subcommand and a file are supplied.
#[expect(
    clippy::redundant_pub_crate,
    reason = "The routing-only binary root imports this entry point without exposing it publicly."
)]
pub(crate) fn main() -> Result<ExitCode> {
    let cli = Cli::parse();
    let color = match cli.color {
        ColorChoice::Always => true,
        ColorChoice::Auto => {
            io::stderr().is_terminal()
                && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
                && env::var_os("TERM").is_none_or(|value| value != "dumb")
        }
        ColorChoice::Never => false,
    };

    env_logger::Builder::from_default_env()
        .write_style(if color { WriteStyle::Always } else { WriteStyle::Never })
        .init();

    match (cli.command, cli.file) {
        (Some(command), None) => {
            return execute_command(command, cli.verbose, cli.module.as_deref(), color);
        }
        (None, Some(file)) => commands::run(&file, &[], cli.verbose)?,
        (None, None) => commands::repl(cli.verbose)?,
        (Some(_), Some(_)) => anyhow::bail!("Cannot specify both a subcommand and a file argument"),
    }

    Ok(ExitCode::SUCCESS)
}
