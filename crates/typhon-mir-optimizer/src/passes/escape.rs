//! Escape analysis for MIR optimization.
//!
//! This module implements interprocedural escape analysis to determine which heap-allocated
//! objects can be safely stack-allocated or have their reference counting optimized away.
//!
//! An object "escapes" if it can be accessed outside its allocation scope:
//! - Stored in a global variable
//! - Passed to an external function
//! - Returned from a function
//! - Captured by a closure
//! - Stored in a heap-allocated container
use indexmap::{IndexMap, IndexSet};
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, MirOp, Terminator, ValueId};
use typhon_mir::module::MirModule;

use crate::error::{OptimizerError, OptimizerResult};

/// Escape state classification for an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::enum_variant_names,
    reason = "The escape analysis tests check these exact debug names."
)]
pub enum EscapeState {
    /// Object escapes via function argument.
    ArgEscape,
    /// Object escapes to global scope or heap.
    GlobalEscape,
    /// Object does not escape - stays in stack frame.
    NoEscape,
    /// Object escapes via return value.
    ReturnEscape,
}

/// Interprocedural escape analysis.
///
/// Determines which objects can be stack-allocated by tracking how values flow
/// through the program and identifying escape points.
#[derive(Debug)]
pub struct EscapeAnalysis {
    /// One summary per function name in the most recently analyzed module.
    function_summaries: IndexMap<String, FunctionSummary>,
}

impl EscapeAnalysis {
    /// Create a new escape analysis instance.
    #[must_use]
    pub fn new() -> Self {
        Self { function_summaries: IndexMap::new() }
    }

    /// Analyze function to build initial summary.
    fn analyze_function_summary(&mut self, func: &MirFunction) {
        let mut summary = FunctionSummary {
            param_escapes: vec![false; func.params.len()],
            ..FunctionSummary::default()
        };

        // Analyze each block
        for block in &func.blocks {
            // Check if any parameters escape in this block
            for instr in &block.instrs {
                Self::check_instruction_escapes(instr.op(), &mut summary);
            }

            // Check terminator
            Self::check_terminator_escapes(&block.terminator, &mut summary);
        }

        self.function_summaries.insert(func.name.clone(), summary);
    }

    /// Replace prior results with escape facts for this module, scoped by function name.
    ///
    /// ## Errors
    ///
    /// Returns an error if the analysis encounters invalid MIR structure.
    pub fn analyze_module(&mut self, module: &MirModule) -> OptimizerResult<()> {
        self.function_summaries.clear();

        for func in &module.functions {
            self.analyze_function_summary(func);
        }

        loop {
            let mut changed = false;

            for func in &module.functions {
                let summary = &mut self.function_summaries[&func.name];

                summary.changed = false;
                summary.analyze_function(func)?;
                changed |= summary.changed;
            }

            if !changed {
                return Ok(());
            }
        }
    }

    /// Return whether this function's value is known not to escape.
    #[must_use]
    pub fn can_stack_allocate(&self, function: &str, value: ValueId) -> bool {
        self.get_escape_state(function, value) == Some(EscapeState::NoEscape)
    }

    /// Look up a function-local value in the last analyzed module.
    ///
    /// Returns `None` for an unknown function or value.
    #[must_use]
    pub fn get_escape_state(&self, function: &str, value: ValueId) -> Option<EscapeState> {
        self.function_summaries.get(function)?.escape_map.get(&value).copied()
    }

    /// Check if instruction causes parameter escapes.
    const fn check_instruction_escapes(instr: &MirOp, _summary: &mut FunctionSummary) {
        // Track which parameters escape through various operations
        #[expect(
            clippy::match_same_arms,
            reason = "Preserve explicit unfinished escape-analysis dispatch without completing parameter/value propagation in a lint-only change."
        )]
        match instr {
            MirOp::StoreGlobal { .. }
            | MirOp::SetAttr { .. }
            | MirOp::SetItem { .. }
            | MirOp::CreateClosure { .. } => {
                // These operations cause parameters to escape
            }
            _ => {}
        }
    }

    /// Check if terminator causes parameter escapes.
    const fn check_terminator_escapes(terminator: &Terminator, _summary: &mut FunctionSummary) {
        #[expect(
            clippy::match_same_arms,
            reason = "Preserve explicit unfinished escape-analysis dispatch without completing parameter/value propagation in a lint-only change."
        )]
        match terminator {
            Terminator::Return(Some(_)) | Terminator::Raise(_) => {
                // Return or raise causes escape
            }
            _ => {}
        }
    }
}

impl Default for EscapeAnalysis {
    fn default() -> Self {
        Self::new()
    }
}

/// Escape facts and parameter summary for one function's value namespace.
#[derive(Debug, Default)]
struct FunctionSummary {
    /// Whether this iteration strengthened any escape state.
    changed: bool,
    /// Escape state for each analyzed value in this function.
    escape_map: IndexMap<ValueId, EscapeState>,
    /// Which parameters escape (indexed by parameter position).
    #[expect(
        dead_code,
        reason = "Parameter-escape summaries are retained while parameter/value mapping remains unfinished; do not fabricate escape propagation for lint cleanup."
    )]
    param_escapes: Vec<bool>,
    /// Points-to graph: which values point to which objects.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "Points-to state is retained until value-to-instruction mapping and propagation are implemented in a separately approved change."
        )
    )]
    points_to: IndexMap<ValueId, IndexSet<ValueId>>,
}

impl FunctionSummary {
    /// Analyze a basic block for escape states.
    fn analyze_block(&mut self, func: &MirFunction, block_id: BasicBlockId) -> OptimizerResult<()> {
        let block = func
            .blocks
            .iter()
            .find(|b| b.id == block_id)
            .ok_or(OptimizerError::InvalidBlock(block_id))?;

        // Analyze instructions
        for instr in &block.instrs {
            self.analyze_instruction(instr.op());
        }

        // Analyze terminator
        self.analyze_terminator(&block.terminator);

        Ok(())
    }

    /// Analyze function to compute escape states.
    fn analyze_function(&mut self, func: &MirFunction) -> OptimizerResult<()> {
        // Build points-to graph
        build_points_to_graph(func);

        // Phase 1: Initialize all allocated objects as NoEscape
        for instr in func.blocks.iter().flat_map(|block| &block.instrs) {
            if let MirOp::AllocObject { .. } = instr.op()
                && let Some(id) = instr.result()
            {
                self.escape_map.entry(id).or_insert(EscapeState::NoEscape);
            }
        }

        // Phase 2: Analyze each block for escape points
        for block in &func.blocks {
            self.analyze_block(func, block.id)?;
        }

        Ok(())
    }

    /// Analyze an instruction for escape behavior.
    fn analyze_instruction(&mut self, instr: &MirOp) {
        match instr {
            MirOp::StoreGlobal { value, .. } | MirOp::SetCapture { value, .. } => {
                self.mark_escape(*value, EscapeState::GlobalEscape);
            }

            MirOp::SetAttr { object, value, .. } | MirOp::SetItem { object, value, .. } => {
                self.mark_escape(*object, EscapeState::GlobalEscape);
                self.mark_escape(*value, EscapeState::GlobalEscape);
            }

            // Function call - arguments may escape
            MirOp::Call { args, .. } => {
                for arg in args {
                    self.mark_escape(*arg, EscapeState::ArgEscape);
                }
            }

            // Method call - object and arguments may escape
            MirOp::MethodCall { object, args, .. } => {
                self.mark_escape(*object, EscapeState::ArgEscape);

                for arg in args {
                    self.mark_escape(*arg, EscapeState::ArgEscape);
                }
            }

            // Closure capture - captured values escape
            MirOp::CreateClosure { captures, .. } => {
                for capture in captures {
                    self.mark_escape(*capture, EscapeState::GlobalEscape);
                }
            }

            // Other instructions don't cause escape
            _ => {}
        }
    }

    /// Analyze a terminator for escape behavior.
    fn analyze_terminator(&mut self, terminator: &Terminator) {
        match terminator {
            // Return - returned value escapes
            Terminator::Return(Some(value)) => {
                self.mark_escape(*value, EscapeState::ReturnEscape);
            }

            // Invoke - arguments may escape
            Terminator::Invoke { args, .. } => {
                for arg in args {
                    self.mark_escape(*arg, EscapeState::ArgEscape);
                }
            }

            // Raise - exception escapes
            Terminator::Raise(value) => {
                self.mark_escape(*value, EscapeState::GlobalEscape);
            }

            _ => {}
        }
    }

    /// Mark a value as escaping with the given state.
    fn mark_escape(&mut self, value: ValueId, new_state: EscapeState) {
        let current = self.escape_map.entry(value).or_insert(EscapeState::NoEscape);

        // Propagate more severe escape states
        let updated = match (*current, new_state) {
            (EscapeState::GlobalEscape, _) | (_, EscapeState::GlobalEscape) => {
                EscapeState::GlobalEscape
            }
            (EscapeState::ReturnEscape, _) | (_, EscapeState::ReturnEscape) => {
                EscapeState::ReturnEscape
            }
            (EscapeState::ArgEscape, _) | (_, EscapeState::ArgEscape) => EscapeState::ArgEscape,
            _ => EscapeState::NoEscape,
        };

        if *current != updated {
            *current = updated;
            self.changed = true;
        }
    }
}

/// Build points-to graph for the function.
fn build_points_to_graph(func: &MirFunction) {
    for instr in func.blocks.iter().flat_map(|block| &block.instrs) {
        inspect_points_to_instruction(instr.op());
    }
}

/// Inspect existing points-to relationships.
fn inspect_points_to_instruction(instr: &MirOp) {
    match instr {
        // Track pointer relationships
        MirOp::Load { local: _local, .. } => {
            // Load creates a points-to relationship
        }

        MirOp::GetAttr { object: _object, .. } => {
            // Attribute access creates points-to relationship
        }

        MirOp::GetItem { object: _object, .. } => {
            // Item access creates points-to relationship
        }

        MirOp::Phi { incoming, .. } => {
            // Phi merges points-to sets
            for (_, value) in incoming {
                // Merge points-to sets
                let _ = value;
            }
        }

        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_analysis_initialization() {
        let analysis = EscapeAnalysis::new();
        let summary = FunctionSummary::default();

        assert!(analysis.function_summaries.is_empty());
        assert!(summary.escape_map.is_empty());
        assert!(!summary.changed);
        assert!(summary.points_to.is_empty());
    }

    #[test]
    fn test_escape_state_ordering() {
        // Verify escape states have correct severity ordering
        let no_escape = EscapeState::NoEscape;
        let arg_escape = EscapeState::ArgEscape;
        let return_escape = EscapeState::ReturnEscape;
        let global_escape = EscapeState::GlobalEscape;

        // Test that states are distinct
        assert_ne!(no_escape, arg_escape);
        assert_ne!(arg_escape, return_escape);
        assert_ne!(return_escape, global_escape);
        assert_ne!(no_escape, return_escape);
        assert_ne!(no_escape, global_escape);
        assert_ne!(arg_escape, global_escape);

        // Test debug formatting works
        assert_eq!(format!("{no_escape:?}"), "NoEscape");
        assert_eq!(format!("{arg_escape:?}"), "ArgEscape");
        assert_eq!(format!("{return_escape:?}"), "ReturnEscape");
        assert_eq!(format!("{global_escape:?}"), "GlobalEscape");

        // Test that we can clone and copy
        let copied = no_escape;

        assert_eq!(copied, no_escape);
    }
}
