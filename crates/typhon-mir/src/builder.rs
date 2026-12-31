//! MIR Builder API
//!
//! This module provides an ergonomic builder API for constructing MIR functions.
//! The builder manages SSA value allocation, basic block creation, and instruction emission.

use typhon_source::types::Span;

use crate::block::BasicBlock;
use crate::function::{MirCapture, MirFunction, MirLocal, MirParam};
use crate::instr::{BasicBlockId, LocalId, MirInstr, MirOp, Terminator, ValueId};
use crate::types::MirType;

/// Builder for constructing MIR functions
#[derive(Debug)]
pub struct FunctionBuilder {
    // Blocks are append-only until build(), so each block ID is its index in this vector.
    blocks: Vec<BasicBlock>,
    captures: Vec<MirCapture>,
    current_block: Option<BasicBlockId>,
    locals: Vec<MirLocal>,
    name: String,
    next_block_id: u32,
    next_local_id: u32,
    next_value_id: u32,
    params: Vec<MirParam>,
    return_type: MirType,
}

impl FunctionBuilder {
    /// Create a new function builder
    #[must_use]
    pub fn new(name: String, params: Vec<(String, MirType)>, return_type: MirType) -> Self {
        let mut builder = Self {
            blocks: vec![],
            captures: vec![],
            current_block: None,
            locals: vec![],
            name,
            next_block_id: 0,
            next_local_id: 0,
            next_value_id: 0,
            params: vec![],
            return_type,
        };

        // Create locals for parameters
        for (param_name, param_ty) in params {
            let local_id =
                builder.allocate_local(Some(param_name.clone()), param_ty.clone(), false);

            builder.params.push(MirParam { local: local_id, name: param_name, ty: param_ty });
        }

        builder
    }

    /// Allocate a new local variable
    pub fn allocate_local(&mut self, name: Option<String>, ty: MirType, mutable: bool) -> LocalId {
        let id = LocalId(self.next_local_id);

        self.next_local_id += 1;
        self.locals.push(MirLocal { mutable, name, ty });

        id
    }

    /// Reserve an ID without defining a value. A reservation alone is not a valid operand.
    ///
    /// ## Panics
    ///
    /// Panics on ID exhaustion rather than reusing a previous definition.
    pub const fn allocate_value(&mut self) -> ValueId {
        let id = ValueId(self.next_value_id);

        self.next_value_id = self.next_value_id.checked_add(1).expect("MIR value IDs exhausted");

        id
    }

    /// Build the final MIR function
    #[must_use]
    pub fn build(self) -> MirFunction {
        MirFunction {
            blocks: self.blocks,
            captures: self.captures,
            locals: self.locals,
            name: self.name,
            params: self.params,
            return_type: self.return_type,
            span: Span::default(),
        }
    }

    /// Create a new basic block
    pub fn create_block(&mut self) -> BasicBlockId {
        let id = BasicBlockId(self.next_block_id);

        self.next_block_id += 1;

        let block = BasicBlock {
            id,
            instrs: vec![],
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
            terminator: Terminator::Unreachable,
        };

        self.blocks.push(block);

        id
    }

    /// The block that will receive the next instruction or terminator.
    #[must_use]
    pub const fn current_block(&self) -> Option<BasicBlockId> {
        self.current_block
    }

    /// Append an operation without reserving a value ID.
    ///
    /// ## Panics
    ///
    /// Panics if no valid block is selected or the operation produces a value.
    pub fn emit_effect(&mut self, op: MirOp) {
        self.push_instruction(MirInstr::effect(op));
    }

    /// Append an operation and return its stable function-local result ID.
    ///
    /// ## Panics
    ///
    /// Panics if no valid block is selected, the operation produces no value, or IDs are exhausted.
    pub fn emit_value(&mut self, op: MirOp) -> ValueId {
        let id = self.allocate_value();

        self.push_instruction(MirInstr::value(id, op));

        id
    }

    fn get_block_mut(&mut self, id: BasicBlockId) -> &mut BasicBlock {
        self.blocks.get_mut(id.0 as usize).expect("Block not found")
    }

    /// Check if the current block is terminated
    ///
    /// Returns `true` if the current block has a terminator other than `Unreachable`.
    #[must_use]
    pub fn is_current_block_terminated(&self) -> bool {
        self.current_block
            .and_then(|id| self.blocks.get(id.0 as usize))
            .is_some_and(|block| !matches!(block.terminator, Terminator::Unreachable))
    }

    /// Get the storage type assigned to a parameter or local in this function.
    #[must_use]
    pub fn local_type(&self, local: LocalId) -> Option<&MirType> {
        self.locals.get(local.0 as usize).map(|slot| &slot.ty)
    }

    fn push_instruction(&mut self, instr: MirInstr) {
        let block = self.current_block.expect("No current block set");

        self.get_block_mut(block).instrs.push(instr);
    }

    /// Set captured variables for this function (for closures)
    pub fn set_captures(&mut self, captures: Vec<MirCapture>) {
        self.captures = captures;
    }

    /// Set the terminator for the current block
    ///
    /// # Panics
    ///
    /// Panics if no current block is set via [`switch_to_block`](Self::switch_to_block).
    pub fn set_terminator(&mut self, terminator: Terminator) {
        if let Some(block_id) = self.current_block {
            let block = self.get_block_mut(block_id);

            block.terminator = terminator;
        } else {
            panic!("No current block set");
        }
    }

    /// Switch to building a specific block
    pub const fn switch_to_block(&mut self, block_id: BasicBlockId) {
        self.current_block = Some(block_id);
    }
}
