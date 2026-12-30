//! Type system for semantic analysis.
//!
//! This module provides the type representation and type environment infrastructure
//! for the Typhon type system. It includes:
//!
//! - [`Type`]: Core type representation
//! - [`TypeEnvironment`]: Type environment for tracking type information

mod constraints;
mod environment;
mod r#type;

pub use constraints::{ConstraintSolver, TypeConstraint};
pub use environment::TypeEnvironment;
pub use r#type::{Type, TypeId};
