//! Runtime version and lifecycle initialization.

use crate::errors::Result;

/// Version of the Typhon runtime.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the runtime.
///
/// ## Errors
///
/// Runtime initialization currently always succeeds.
#[expect(
    clippy::unnecessary_wraps,
    reason = "Keep runtime startup fallible while initialization is a no-op."
)]
pub fn initialize() -> Result<()> {
    Ok(())
}
