//! Standard-library version metadata.

/// Version of the Typhon standard library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::VERSION;

    #[test]
    fn test_version() {
        assert_ne!(VERSION, "");
    }
}
