//! Format command implementation

use std::path::PathBuf;

/// Format Typhon source files
///
/// ## Errors
///
/// Returns an error because `typhon fmt` is not implemented.
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(paths: Vec<PathBuf>, check: bool, verbose: bool) -> anyhow::Result<()> {
    let paths_to_format = if paths.is_empty() { vec![PathBuf::from(".")] } else { paths };

    if verbose {
        println!("Formatting files in: {paths_to_format:?}");

        if check {
            println!("Check mode: will not modify files");
        }
    }

    anyhow::bail!("`typhon fmt` is not implemented")
}
