//! Dataflow analysis infrastructure for MIR optimization.
mod cfg;

mod dataflow;

mod dominance;

mod liveness;

mod use_def;

pub use cfg::ControlFlowGraph;
pub use dataflow::{DataflowAnalysis, DataflowDirection, DataflowResults, run_dataflow};
pub use dominance::{DominanceFrontiers, DominatorTree};
pub use liveness::LivenessAnalysis;
pub use use_def::{DefSite, UseDefChains};
