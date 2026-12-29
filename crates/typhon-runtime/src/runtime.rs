//! Runtime version and lifecycle initialization.

use crate::errors::Result;

/// Version of the Typhon runtime.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the runtime.
///
/// ## Errors
///
/// Runtime initialization currently always succeeds.
pub fn initialize() -> Result<()> {
    Ok(())
}
