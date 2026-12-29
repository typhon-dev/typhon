//! REPL command implementation

use anyhow::Result;
use typhon_repl::repl;

/// Execute the REPL
///
/// ## Errors
///
/// Returns the REPL editor error if initialization or adding a history entry fails.
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(verbose: bool) -> Result<()> {
    if verbose {
        println!("Starting Typhon REPL...");
    }

    // Launch the REPL from typhon-repl crate
    // For now, we'll use a simple approach - in the future we can integrate more deeply
    Ok(repl::run(verbose)?)
}
