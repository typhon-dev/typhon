//! Basic Blocks and Control Flow
//!
//! This module defines basic blocks and control flow structures for MIR.
//! Basic blocks are single-entry, single-exit code sequences with explicit control flow.

use crate::instr::{BasicBlockId, LocalId, MirInstr, Terminator};
use crate::types::TypeId;

/// A basic block in the MIR CFG
#[derive(Debug, Clone)]
pub struct BasicBlock {
    /// Unique identifier
    pub id: BasicBlockId,
    /// Instructions in this block
    pub instrs: Vec<MirInstr>,
    /// Exception landing pad (if this block can throw)
    pub landing_pad: Option<LandingPad>,
    /// Predecessors in the CFG
    pub predecessors: Vec<BasicBlockId>,
    /// Successors in the CFG
    pub successors: Vec<BasicBlockId>,
    /// Terminator instruction
    pub terminator: Terminator,
}

/// Exception handler (catch clause)
#[derive(Debug, Clone, Copy)]
pub struct ExceptionHandler {
    /// Exception type to catch (None = catch all)
    pub exception_type: Option<TypeId>,
    /// Handler block
    pub handler_block: BasicBlockId,
}

/// Exception landing pad
#[derive(Debug, Clone)]
pub struct LandingPad {
    /// Cleanup block (finally clause)
    pub cleanup: Option<BasicBlockId>,
    /// Local variable to store caught exception
    pub exception_var: LocalId,
    /// Exception handlers (type, handler block)
    pub handlers: Vec<ExceptionHandler>,
}
