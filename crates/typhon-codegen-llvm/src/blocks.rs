//! Basic block translation.
//!
//! This module handles the translation of MIR basic blocks to LLVM IR.
//! Basic blocks are single-entry, single-exit sequences of instructions with
//! explicit control flow terminators.

use inkwell::values::FunctionValue;
use typhon_mir::block::BasicBlock as MirBasicBlock;
use typhon_mir::instr::{MirOp, ValueId};
use typhon_mir::validation::{self, ValueError};

use crate::context::CodegenContext;
use crate::error::{CodegenError, CodegenResult};
use crate::instructions;

/// Creates LLVM basic blocks for all MIR basic blocks.
///
/// This function pre-creates all LLVM basic blocks and stores them in the context
/// before translating any instructions. This two-phase approach is necessary because
/// branch instructions need to reference target blocks that may not have been
/// translated yet.
///
/// ## Arguments
///
/// - `ctx` - Code generation context
/// - `mir_blocks` - Slice of MIR basic blocks to create
/// - `llvm_func` - LLVM function to append blocks to
///
/// ## Example
///
/// ```rust
/// # use inkwell::context::Context;
/// # use typhon_codegen_llvm::context::CodegenContext;
/// # let llvm = Context::create();
/// # let mut ctx = CodegenContext::new(&llvm, llvm.create_module("demo"), llvm.create_builder());
/// # let function = ctx.module.add_function("demo", llvm.void_type().fn_type(&[], false), None);
/// # use typhon_mir::block::BasicBlock;
/// # use typhon_mir::instr::{BasicBlockId, Terminator};
/// # let blocks = [BasicBlock {
/// #     id: BasicBlockId(0), instrs: vec![], landing_pad: None,
/// #     predecessors: vec![], successors: vec![], terminator: Terminator::Return(None),
/// # }];
/// use typhon_codegen_llvm::blocks::create_basic_blocks;
/// create_basic_blocks(&mut ctx, &blocks, function);
/// assert_eq!(ctx.get_block(blocks[0].id)?.get_parent(), Some(function));
/// # Ok::<(), typhon_codegen_llvm::error::CodegenError>(())
/// ```
pub fn create_basic_blocks<'ctx>(
    ctx: &mut CodegenContext<'ctx>,
    mir_blocks: &[MirBasicBlock],
    llvm_func: FunctionValue<'ctx>,
) {
    for block in mir_blocks {
        let bb_name = format!("bb{}", block.id.0);
        let llvm_bb = ctx.context.append_basic_block(llvm_func, &bb_name);

        ctx.set_block(block.id, llvm_bb);
    }
}

/// Schedule definitions before their non-phi users, including in disconnected code.
/// The resulting order controls only translation, never the layout or control flow of the IR.
fn definition_order(blocks: &[MirBasicBlock]) -> CodegenResult<Vec<usize>> {
    let definitions = validation::validate_values(blocks).map_err(|err| match err {
        ValueError::Missing(id) => CodegenError::ValueNotFound(id),
        ValueError::Duplicate(_) => CodegenError::InvalidFunction(err.to_string()),
    })?;
    let mut users = vec![vec![]; blocks.len()];
    let mut dependencies = vec![0usize; blocks.len()];
    let mut order = Vec::with_capacity(blocks.len());

    for (index, block) in blocks.iter().enumerate() {
        let mut record = |operand: ValueId| {
            // Value validation has already checked every reference. Within a block, preserve
            // instruction order so ordinary forward references still fail at translation.
            let producer = definitions[&operand];

            if producer != index {
                dependencies[index] += 1;
                users[producer].push(index);
            }
        };

        for instr in &block.instrs {
            if !matches!(instr.op(), MirOp::Phi { .. }) {
                instr.op().for_each_operand(&mut record);
            }
        }

        block.terminator.for_each_operand(record);

        if dependencies[index] == 0 {
            order.push(index);
        }
    }

    // Each use, including repeated operands, releases exactly one dependency.
    let mut next = 0;

    while next < order.len() {
        for &user in &users[order[next]] {
            dependencies[user] -= 1;

            if dependencies[user] == 0 {
                order.push(user);
            }
        }

        next += 1;
    }

    if order.len() != blocks.len() {
        return Err(CodegenError::InvalidFunction("Cyclic non-phi value dependencies".to_owned()));
    }

    Ok(order)
}

/// Translates all MIR basic blocks to LLVM IR.
///
/// For each basic block, this function:
/// 1. Positions the builder at the start of the block
/// 2. Translates all instructions in sequence
/// 3. Translates the terminator instruction
///
/// LLVM blocks retain MIR layout order. Translation follows value dependencies even in
/// unreachable blocks so definitions are available at their uses.
/// Only value-producing operations bind an explicit MIR result ID. Phi inputs are
/// connected after all blocks have been translated, including loop backedges.
///
/// ## Arguments
///
/// - `ctx` - Code generation context
/// - `mir_blocks` - Slice of MIR basic blocks to translate
///
/// ## Returns
///
/// `Ok(())` if all blocks were translated successfully.
///
/// ## Errors
///
/// Returns an error if:
///
/// - A value ID is defined twice, missing, or inconsistent with the translated result
/// - A block is not found in the context
/// - Instruction translation fails
/// - Terminator translation fails
///
/// ## Example
///
/// ```rust
/// # use inkwell::context::Context;
/// # use typhon_codegen_llvm::context::CodegenContext;
/// # let llvm = Context::create();
/// # let mut ctx = CodegenContext::new(&llvm, llvm.create_module("demo"), llvm.create_builder());
/// # let function = ctx.module.add_function("demo", llvm.void_type().fn_type(&[], false), None);
/// # use typhon_mir::block::BasicBlock;
/// # use typhon_mir::instr::{BasicBlockId, Terminator};
/// # let blocks = [BasicBlock {
/// #     id: BasicBlockId(0), instrs: vec![], landing_pad: None,
/// #     predecessors: vec![], successors: vec![], terminator: Terminator::Return(None),
/// # }];
/// use typhon_codegen_llvm::blocks::create_basic_blocks;
/// create_basic_blocks(&mut ctx, &blocks, function);
/// typhon_codegen_llvm::blocks::translate_blocks(&mut ctx, &blocks)?;
/// assert!(function.verify(true));
/// # Ok::<(), typhon_codegen_llvm::error::CodegenError>(())
/// ```
pub fn translate_blocks(
    ctx: &mut CodegenContext<'_>,
    mir_blocks: &[MirBasicBlock],
) -> CodegenResult<()> {
    // The same context can compile multiple functions with overlapping value IDs.
    ctx.values.clear();

    let mut phis = vec![];

    for index in definition_order(mir_blocks)? {
        let block = &mir_blocks[index];
        let llvm_bb = ctx.get_block(block.id)?;

        ctx.builder.position_at_end(llvm_bb);

        for instr in &block.instrs {
            let result = match instr.op() {
                MirOp::Phi { incoming, ty } => {
                    let phi = instructions::create_phi(ctx, ty)?;

                    phis.push((phi, incoming));

                    Some(phi.as_basic_value())
                }
                op => instructions::translate_instruction(ctx, op)?,
            };

            match (instr.result(), result) {
                (Some(id), Some(value)) => ctx.set_value(id, value),
                (None, None) => {}
                _ => {
                    return Err(CodegenError::InstructionTranslationError(format!(
                        "LLVM result does not match MIR instruction {instr:?}"
                    )));
                }
            }
        }

        instructions::translate_terminator(ctx, &block.terminator)?;
    }

    for (phi, incoming) in phis {
        instructions::add_phi_incoming(ctx, phi, incoming)?;
    }

    Ok(())
}
