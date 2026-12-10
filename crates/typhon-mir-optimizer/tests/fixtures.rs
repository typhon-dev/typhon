//! Test fixtures and utilities.

// Cargo also compiles this file as a standalone integration-test target.
#[path = "fixtures/builders.rs"]
mod builders;
#[path = "fixtures/helpers.rs"]
mod helpers;
#[path = "fixtures/validators.rs"]
mod validators;

pub use builders::*;
pub use helpers::*;
pub use validators::*;
