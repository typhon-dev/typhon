//! Test command implementation

/// Run tests
///
/// ## Errors
///
/// Returns an error because `typhon test` is not implemented.
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(
    pattern: Option<&str>,
    release: bool,
    ignored: bool,
    verbose: bool,
) -> anyhow::Result<()> {
    if verbose {
        println!("Running tests");

        if let Some(p) = pattern {
            println!("Pattern: {p}");
        }

        println!("Release mode: {release}");
        println!("Include ignored: {ignored}");
    }

    anyhow::bail!("`typhon test` is not implemented")
}
