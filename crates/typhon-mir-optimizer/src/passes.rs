//! Optimization passes for MIR.
mod constant_fold;

mod dead_code;

mod escape;

mod inline;

mod refcount;

mod ssa;

pub use constant_fold::ConstantFolder;
pub use dead_code::DeadCodeEliminator;
pub use escape::{EscapeAnalysis, EscapeState};
pub use inline::{CallGraph, FunctionInliner};
pub use refcount::RefCountOptimizer;
pub use ssa::{VariableRenamer, compute_definitions, construct_ssa, insert_phi_nodes};
