//! Basic block translation.
//!
//! This module handles the translation of MIR basic blocks to LLVM IR.
//! Basic blocks are single-entry, single-exit sequences of instructions with
//! explicit control flow terminators.

use inkwell::values::FunctionValue;
use typhon_mir::block::BasicBlock as MirBasicBlock;
use typhon_mir::instr::ValueId;

use crate::context::CodegenContext;
use crate::error::CodegenResult;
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

/// Translates all MIR basic blocks to LLVM IR.
///
/// For each basic block, this function:
/// 1. Positions the builder at the start of the block
/// 2. Translates all instructions in sequence
/// 3. Translates the terminator instruction
///
/// Instructions that produce values are stored in the context with their `ValueId`.
/// IDs start at zero for the function and continue across blocks in stored order.
/// Every instruction consumes an ID, including side-effect-only instructions such as
/// `Store`, matching [`FunctionBuilder::add_instruction`]. Terminators do not consume IDs.
///
/// [`FunctionBuilder::add_instruction`]: typhon_mir::builder::FunctionBuilder::add_instruction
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
    // Track the next value ID across all blocks
    let mut next_value_id = 0u32;

    for block in mir_blocks {
        let llvm_bb = ctx.get_block(block.id)?;

        ctx.builder.position_at_end(llvm_bb);

        // Translate instructions and track their value IDs
        for instr in &block.instrs {
            if let Some(value) = instructions::translate_instruction(ctx, instr)? {
                // Store the value with its sequential ID
                ctx.set_value(ValueId(next_value_id), value);
            }

            next_value_id += 1;
        }

        // Translate terminator
        instructions::translate_terminator(ctx, &block.terminator)?;
    }

    Ok(())
}
