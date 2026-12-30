//! Init command implementation

use std::env;

/// Initialize a new Typhon project in the current directory
///
/// ## Errors
///
/// Returns an error because `typhon init` is not implemented.
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(name: Option<String>, verbose: bool) -> anyhow::Result<()> {
    let project_name = name.unwrap_or_else(|| {
        env::current_dir()
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
            .unwrap_or_else(|| "typhon-project".to_string())
    });

    if verbose {
        println!("Initializing project: {project_name}");
    }

    anyhow::bail!("`typhon init` is not implemented")
}
