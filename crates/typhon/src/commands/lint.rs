//! Lint command implementation

use std::path::PathBuf;

/// Lint Typhon source files
///
/// ## Errors
///
/// Returns an error because `typhon lint` is not implemented.
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(paths: Vec<PathBuf>, fix: bool, verbose: bool) -> anyhow::Result<()> {
    let paths_to_lint = if paths.is_empty() { vec![PathBuf::from(".")] } else { paths };

    if verbose {
        println!("Linting files in: {paths_to_lint:?}");

        if fix {
            println!("Auto-fix mode enabled");
        }
    }

    anyhow::bail!("`typhon lint` is not implemented")
}
