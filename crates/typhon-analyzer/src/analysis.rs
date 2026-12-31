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
mod entry;

pub use control_flow::{BasicBlock, ControlFlowGraph};
pub use r#core::analyze_module;
pub use dead_code::{DeadCodeDetector, DeadCodeWarning, WarningSeverity};
pub use definite_assignment::DefiniteAssignmentAnalyzer;
pub use entry::validate_entry;
