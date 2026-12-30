//! Test fixtures and utilities.
#[path = "builders.rs"]
mod builders;

#[path = "validators.rs"]
mod validators;

pub use builders::{OptimizationFixture, optimization};
pub use validators::FunctionCounts;
