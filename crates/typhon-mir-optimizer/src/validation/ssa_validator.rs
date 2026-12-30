//! SSA form validation.
//!
//! This module provides validators to check that MIR is in valid SSA form.
use rustc_hash::FxHashSet;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, LocalId, MirOp, ValueId};

use crate::error::{OptimizerError, OptimizerResult};

/// Validation errors specific to SSA form.
#[derive(Debug)]
pub enum SsaValidationError {
    /// Phi node with incorrect predecessor count
    InvalidPhiPredecessors { block: BasicBlockId, expected: usize, actual: usize },
    /// Phi node in wrong location
    MisplacedPhi { block: BasicBlockId, instruction: usize },
    /// Multiple assignments to the same variable
    MultipleAssignment { local: LocalId, function: String },
    /// Use of undefined value
    UndefinedValue { value: ValueId, block: BasicBlockId },
}

/// Validator for SSA properties.
#[derive(Clone, Copy, Debug)]
pub struct SsaValidator;

impl SsaValidator {
    /// Check that all value uses are dominated by their definitions.
    ///
    /// This check is not implemented and currently always succeeds.
    ///
    /// ## Errors
    ///
    /// No errors are currently returned.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "Keep the validator result type until dominance violations can be reported."
    )]
    pub const fn check_dominance(_func: &MirFunction) -> OptimizerResult<()> {
        // Simplified implementation - proper dominance checking requires
        // the dominance tree from analysis::dominance
        Ok(())
    }

    /// Check local assignments and phi structure without checking dominance.
    ///
    /// Checks:
    /// - No local is defined twice, counting parameters as initial definitions
    /// - Phi nodes are only at block starts
    /// - Phi nodes have correct number of predecessors
    ///
    /// ## Errors
    ///
    /// Returns an error for repeated local assignments or invalid phi placement or predecessors.
    pub fn validate(func: &MirFunction) -> OptimizerResult<()> {
        check_single_assignment(func)?;
        check_phi_placement(func)?;
        check_phi_predecessors(func)?;

        Ok(())
    }
}

/// Validate one block's phi constraints, preserving validation order.
fn check_block_phi_placement(block: &BasicBlock) -> OptimizerResult<()> {
    let mut seen_non_phi = false;

    for (idx, instr) in block.instrs.iter().enumerate() {
        match instr.op() {
            MirOp::Phi { .. } if seen_non_phi => {
                return Err(OptimizerError::SsaViolation(format!(
                    "Phi node at instruction {} in block {:?} appears after \
                                 non-phi instruction",
                    idx, block.id
                )));
            }
            MirOp::Phi { .. } => {}
            _ => {
                seen_non_phi = true;
            }
        }
    }

    Ok(())
}

/// Validate one block's phi constraints, preserving validation order.
fn check_block_phi_predecessors(block: &BasicBlock) -> OptimizerResult<()> {
    for (idx, instr) in block.instrs.iter().enumerate() {
        if let MirOp::Phi { incoming, .. } = instr.op() {
            if incoming.len() != block.predecessors.len() {
                return Err(OptimizerError::SsaViolation(format!(
                    "Phi node at instruction {} in block {:?} has {} incoming edges but \
                             {} predecessors",
                    idx,
                    block.id,
                    incoming.len(),
                    block.predecessors.len()
                )));
            }

            // Check that all predecessors are represented
            let phi_blocks: FxHashSet<BasicBlockId> =
                incoming.iter().map(|(block_id, _)| *block_id).collect();
            let pred_blocks: FxHashSet<BasicBlockId> = block.predecessors.iter().copied().collect();

            if phi_blocks != pred_blocks {
                return Err(OptimizerError::SsaViolation(format!(
                    "Phi node at instruction {} in block {:?} has mismatched \
                             predecessor blocks",
                    idx, block.id
                )));
            }
        }
    }

    Ok(())
}

/// Check an instruction against the existing local-definition set.
fn check_instruction_assignment(
    instr: &MirOp,
    name: &str,
    defined_locals: &mut FxHashSet<LocalId>,
) -> OptimizerResult<()> {
    #[expect(
        clippy::match_same_arms,
        reason = "Phi instructions intentionally define SSA values rather than locals; retain that explicit distinction from other ignored instructions."
    )]
    match instr {
        MirOp::Store { local, .. } => {
            if !defined_locals.insert(*local) {
                return Err(OptimizerError::SsaViolation(format!(
                    "Local {local:?} defined multiple times in function {name}"
                )));
            }
        }
        MirOp::Phi { .. } => {
            // Phi nodes define a new SSA value, not a local
            // In proper SSA, each phi would assign to a unique SSA register
        }
        _ => {}
    }

    Ok(())
}

/// Check that phi nodes are properly placed.
///
/// Phi nodes must appear at the start of blocks (before any other instructions).
fn check_phi_placement(func: &MirFunction) -> OptimizerResult<()> {
    for block in &func.blocks {
        check_block_phi_placement(block)?;
    }

    Ok(())
}

/// Check that phi nodes have correct number of incoming edges.
///
/// Each phi node must have exactly one incoming value per predecessor block.
fn check_phi_predecessors(func: &MirFunction) -> OptimizerResult<()> {
    for block in &func.blocks {
        check_block_phi_predecessors(block)?;
    }

    Ok(())
}

/// Reject repeated definitions without requiring every local to be assigned.
fn check_single_assignment(func: &MirFunction) -> OptimizerResult<()> {
    let mut defined_locals: FxHashSet<LocalId> = FxHashSet::default();

    // Parameters are implicitly defined
    for param in &func.params {
        defined_locals.insert(param.local);
    }

    for block in &func.blocks {
        for instr in &block.instrs {
            check_instruction_assignment(instr.op(), &func.name, &mut defined_locals)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use typhon_mir::block::BasicBlock;
    use typhon_mir::function::{MirFunction, MirLocal, MirParam};
    use typhon_mir::instr::{MirConst, MirInstr, Terminator};
    use typhon_mir::types::MirType;
    use typhon_source::types::Span;

    use super::*;

    #[test]
    fn test_misplaced_phi() {
        let func = MirFunction {
            name: "test".to_string(),
            params: vec![],
            return_type: MirType::Int,
            locals: vec![],
            blocks: vec![BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![
                    MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(42))),
                    MirInstr::value(ValueId(1), MirOp::Phi {
                        incoming: vec![(BasicBlockId(1), ValueId(0))],
                        ty: MirType::Int,
                    }),
                ],
                terminator: Terminator::Return(Some(ValueId(1))),
                landing_pad: None,
                predecessors: vec![BasicBlockId(1)],
                successors: vec![],
            }],
            captures: vec![],
            span: Span::default(),
        };

        assert!(SsaValidator::validate(&func).is_err());
    }

    #[test]
    fn test_multiple_assignment() {
        let func = MirFunction {
            name: "test".to_string(),
            params: vec![],
            return_type: MirType::Int,
            locals: vec![MirLocal {
                name: Some("x".to_string()),
                ty: MirType::Int,
                mutable: false,
            }],
            blocks: vec![BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![
                    MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
                    MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }),
                    MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))),
                    MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(1) }),
                ],
                terminator: Terminator::Return(None),
                landing_pad: None,
                predecessors: vec![],
                successors: vec![],
            }],
            captures: vec![],
            span: Span::default(),
        };

        assert!(SsaValidator::validate(&func).is_err());
    }

    #[test]
    fn test_valid_ssa() {
        let func = MirFunction {
            name: "test".to_string(),
            params: vec![MirParam { name: "x".to_string(), local: LocalId(0), ty: MirType::Int }],
            return_type: MirType::Int,
            locals: vec![
                MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: false },
                MirLocal { name: Some("y".to_string()), ty: MirType::Int, mutable: false },
            ],
            blocks: vec![BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![
                    MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(42))),
                    MirInstr::effect(MirOp::Store { local: LocalId(1), value: ValueId(0) }),
                ],
                terminator: Terminator::Return(Some(ValueId(0))),
                landing_pad: None,
                predecessors: vec![],
                successors: vec![],
            }],
            captures: vec![],
            span: Span::default(),
        };

        assert!(SsaValidator::validate(&func).is_ok());
    }
}
