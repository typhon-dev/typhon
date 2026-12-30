//! Watch command implementation

/// Watch for changes and rebuild
///
/// ## Errors
///
/// Returns an error because `typhon watch` is not implemented.
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(command: &str, verbose: bool) -> anyhow::Result<()> {
    if verbose {
        println!("Watch mode for command: {command}");
    }

    anyhow::bail!("`typhon watch` is not implemented")
}
