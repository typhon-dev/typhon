//! Runtime lifecycle regression tests.

use crate::runtime::{VERSION, initialize};

#[test]
fn test_initialization() {
    assert!(initialize().is_ok());
}

#[test]
fn test_version() {
    assert_ne!(VERSION, "");
}
