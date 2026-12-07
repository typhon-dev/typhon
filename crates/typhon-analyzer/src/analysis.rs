//! Control flow and semantic validation analysis.
//!
//! This module provides the infrastructure for semantic validation including:
//! - Control flow graph construction and analysis
//! - Definite assignment checking
//! - Dead code detection

mod control_flow;
mod core;
mod dead_code;
mod definite_assignment;

pub use control_flow::*;
pub use r#core::*;
pub use dead_code::*;
pub use definite_assignment::*;
