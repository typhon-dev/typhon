//! Run command implementation

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

/// Execute a Typhon file
///
/// ## Errors
///
/// Returns an error if the input file cannot be read as UTF-8.
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(file: &Path, args: &[String], verbose: bool) -> Result<()> {
    if verbose {
        println!("Running file: {}", file.display());

        if !args.is_empty() {
            println!("Arguments: {args:?}");
        }
    }

    // Read the source file
    let source = fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    if verbose {
        println!("File size: {} bytes", source.len());
    }

    // TODO: Implement actual execution
    // For now, just parse and report success
    println!("File execution not yet implemented");
    println!("Would execute: {}", file.display());

    Ok(())
}
