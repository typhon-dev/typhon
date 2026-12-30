//! New project command implementation

/// Create a new Typhon project
///
/// ## Errors
///
/// Returns an error because `typhon new` is not implemented.
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(name: &str, template: Option<&str>, verbose: bool) -> anyhow::Result<()> {
    if verbose {
        println!("Creating new project: {name}");

        if let Some(t) = template {
            println!("Using template: {t}");
        }
    }

    anyhow::bail!("`typhon new` is not implemented")
}
