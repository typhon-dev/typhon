//! Typhon REPL
//!
//! Interactive REPL (Read-Eval-Print Loop) for the Typhon programming language.

use clap::Parser;
use rustyline::error::ReadlineError;
use typhon_repl::repl;

/// The Typhon programming language REPL
#[derive(Parser, Debug)]
#[clap(version, about, long_about = None)]
struct Args {
    /// Load an initial file
    #[clap(short, long, value_parser)]
    file: Option<String>,

    /// Show verbose output
    #[clap(short, long)]
    verbose: bool,
}

#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
/// Runs the interactive-shell command.
///
/// ## Errors
///
/// Returns an editor initialization or history-entry error from the REPL.
#[expect(
    clippy::redundant_pub_crate,
    reason = "The routing-only binary root imports this entry point without exposing it publicly."
)]
pub(crate) fn main() -> Result<(), ReadlineError> {
    // Initialize logging
    env_logger::init();

    // Parse command-line arguments
    let args = Args::parse();

    // If a file was specified, show a message (not yet implemented)
    if let Some(file_path) = &args.file {
        if args.verbose {
            println!("Loading file: {file_path}");
        }

        println!("File loading not implemented yet");
    }

    // Run the REPL
    repl::run(args.verbose)
}
