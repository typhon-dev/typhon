//! Typhon Standard Library
//!
//! This library provides the standard library for the Typhon programming language.

use std::{error, result};

pub mod builtins;
pub mod collections;
pub mod errors;
pub mod io;
pub mod utils;

/// Version of the Typhon standard library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Error type for the standard library
pub type Result<T> = result::Result<T, Box<dyn error::Error>>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
}
