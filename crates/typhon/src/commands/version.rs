//! Version command implementation

use typhon_runtime::runtime;

/// Show version information
#[expect(
    clippy::print_stdout,
    reason = "This function implements the user-facing terminal output contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(detailed: bool) {
    if detailed {
        println!("Typhon CLI v{}", env!("CARGO_PKG_VERSION"));
        println!("Typhon Compiler v{}", runtime::VERSION);
        println!("Typhon Runtime v{}", runtime::VERSION);
        println!();
        println!("Build information:");
        println!("  Rust version: {}", env!("CARGO_PKG_RUST_VERSION"));
    } else {
        println!("typhon {}", env!("CARGO_PKG_VERSION"));
    }
}
