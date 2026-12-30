//! Control flow translation tests.
//!
//! Tests for MIR basic block and terminator translation to LLVM IR.

#[path = "fixtures/context.rs"]
pub mod fixtures;

use fixtures::{TestContext, context};
use inkwell::context::Context;
use inkwell::values::FunctionValue;
use typhon_codegen_llvm::context::CodegenContext;
use typhon_codegen_llvm::error::CodegenError;
use typhon_codegen_llvm::{blocks, instructions};
use typhon_mir::block::BasicBlock;
use typhon_mir::instr::{BasicBlockId, MirConst, MirInstr, Terminator, ValueId};
use typhon_mir::types::MirType;

trait ControlFlow<'ctx> {
    fn create_test_function(&self, name: &str) -> FunctionValue<'ctx>;
}

impl<'ctx> ControlFlow<'ctx> for CodegenContext<'ctx> {
    /// Helper to create a simple LLVM function for testing.
    fn create_test_function(&self, name: &str) -> FunctionValue<'ctx> {
        let void_type = self.context.void_type();
        let fn_type = void_type.fn_type(&[], false);

        self.module.add_function(name, fn_type, None)
    }
}

#[rstest::rstest]
fn test_branch_terminator(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create two blocks
    let bb0 = ctx.context.append_basic_block(func, "bb0");
    let bb1 = ctx.context.append_basic_block(func, "bb1");

    ctx.set_block(BasicBlockId(0), bb0);
    ctx.set_block(BasicBlockId(1), bb1);
    ctx.builder.position_at_end(bb0);

    let terminator = Terminator::Branch(BasicBlockId(1));
    let result = instructions::translate_terminator(&ctx, &terminator);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_complete_if_else_cfg(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create condition value
    let cond_id = ValueId(0);
    let bool_val = ctx.context.bool_type().const_int(1, false);

    ctx.set_value(cond_id, bool_val.into());

    // Create blocks representing: if (condition) { block1 } else { block2 } return;
    let blocks = vec![
        BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![MirInstr::Const(MirConst::Bool(true))],
            terminator: Terminator::CondBranch {
                condition: cond_id,
                then_block: BasicBlockId(1),
                else_block: BasicBlockId(2),
            },
            landing_pad: None,
            predecessors: vec![],
            successors: vec![BasicBlockId(1), BasicBlockId(2)],
        },
        BasicBlock {
            id: BasicBlockId(1),
            instrs: vec![],
            terminator: Terminator::Branch(BasicBlockId(3)),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![BasicBlockId(3)],
        },
        BasicBlock {
            id: BasicBlockId(2),
            instrs: vec![],
            terminator: Terminator::Branch(BasicBlockId(3)),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![BasicBlockId(3)],
        },
        BasicBlock {
            id: BasicBlockId(3),
            instrs: vec![],
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![BasicBlockId(1), BasicBlockId(2)],
            successors: vec![],
        },
    ];

    blocks::create_basic_blocks(&mut ctx, &blocks, func);

    assert_eq!(func.get_basic_blocks().len(), blocks.len());

    let result = blocks::translate_blocks(&mut ctx, &blocks);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_complete_loop_cfg(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create condition value
    let cond_id = ValueId(0);
    let bool_val = ctx.context.bool_type().const_int(1, false);

    ctx.set_value(cond_id, bool_val.into());

    // Create blocks representing: while (condition) { body } return;
    let blocks = vec![
        BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![MirInstr::Const(MirConst::Bool(true))],
            terminator: Terminator::CondBranch {
                condition: cond_id,
                then_block: BasicBlockId(1),
                else_block: BasicBlockId(2),
            },
            landing_pad: None,
            predecessors: vec![BasicBlockId(1)],
            successors: vec![BasicBlockId(1), BasicBlockId(2)],
        },
        BasicBlock {
            id: BasicBlockId(1),
            instrs: vec![],
            terminator: Terminator::Branch(BasicBlockId(0)),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![BasicBlockId(0)],
        },
        BasicBlock {
            id: BasicBlockId(2),
            instrs: vec![],
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![],
        },
    ];

    blocks::create_basic_blocks(&mut ctx, &blocks, func);

    assert_eq!(func.get_basic_blocks().len(), blocks.len());

    let result = blocks::translate_blocks(&mut ctx, &blocks);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_cond_branch_with_i1(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create condition value (i1)
    let value_id = ValueId(0);
    let bool_val = ctx.context.bool_type().const_int(1, false);

    ctx.set_value(value_id, bool_val.into());

    // Create blocks
    let bb0 = ctx.context.append_basic_block(func, "bb0");
    let bb1 = ctx.context.append_basic_block(func, "bb1");
    let bb2 = ctx.context.append_basic_block(func, "bb2");

    ctx.set_block(BasicBlockId(0), bb0);
    ctx.set_block(BasicBlockId(1), bb1);
    ctx.set_block(BasicBlockId(2), bb2);
    ctx.builder.position_at_end(bb0);

    let terminator = Terminator::CondBranch {
        condition: value_id,
        then_block: BasicBlockId(1),
        else_block: BasicBlockId(2),
    };
    let result = instructions::translate_terminator(&ctx, &terminator);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_cond_branch_with_object(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create condition value (pointer - object)
    let value_id = ValueId(0);
    let ptr_type = ctx.context.ptr_type(inkwell::AddressSpace::default());
    let ptr_val = ptr_type.const_null();

    ctx.set_value(value_id, ptr_val.into());

    // Create blocks
    let bb0 = ctx.context.append_basic_block(func, "bb0");
    let bb1 = ctx.context.append_basic_block(func, "bb1");
    let bb2 = ctx.context.append_basic_block(func, "bb2");

    ctx.set_block(BasicBlockId(0), bb0);
    ctx.set_block(BasicBlockId(1), bb1);
    ctx.set_block(BasicBlockId(2), bb2);
    ctx.builder.position_at_end(bb0);

    let terminator = Terminator::CondBranch {
        condition: value_id,
        then_block: BasicBlockId(1),
        else_block: BasicBlockId(2),
    };
    let result = instructions::translate_terminator(&ctx, &terminator);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_create_basic_blocks_multiple(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");
    let blocks = vec![
        BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![],
            terminator: Terminator::Branch(BasicBlockId(1)),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![BasicBlockId(1)],
        },
        BasicBlock {
            id: BasicBlockId(1),
            instrs: vec![],
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![],
        },
    ];

    blocks::create_basic_blocks(&mut ctx, &blocks, func);

    assert_eq!(func.get_basic_blocks().len(), blocks.len());

    // Verify all blocks were created
    assert!(ctx.get_block(BasicBlockId(0)).is_ok());
    assert!(ctx.get_block(BasicBlockId(1)).is_ok());
}

#[rstest::rstest]
fn test_create_basic_blocks_single(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");
    let block = BasicBlock {
        id: BasicBlockId(0),
        instrs: vec![],
        terminator: Terminator::Return(None),
        landing_pad: None,
        predecessors: vec![],
        successors: vec![],
    };

    blocks::create_basic_blocks(&mut ctx, &[block], func);

    assert_eq!(func.get_basic_blocks().len(), 1);

    // Verify block was created
    let bb = ctx.get_block(BasicBlockId(0));

    assert!(bb.is_ok());
}

#[rstest::rstest]
fn test_invoke_terminator_not_implemented(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create callee value
    let value_id = ValueId(0);
    let ptr_type = ctx.context.ptr_type(inkwell::AddressSpace::default());
    let ptr_val = ptr_type.const_null();

    ctx.set_value(value_id, ptr_val.into());

    // Create blocks
    let bb0 = ctx.context.append_basic_block(func, "bb0");
    let bb1 = ctx.context.append_basic_block(func, "bb1");
    let bb2 = ctx.context.append_basic_block(func, "bb2");

    ctx.set_block(BasicBlockId(0), bb0);
    ctx.set_block(BasicBlockId(1), bb1);
    ctx.set_block(BasicBlockId(2), bb2);
    ctx.builder.position_at_end(bb0);

    let terminator = Terminator::Invoke {
        callee: value_id,
        args: vec![],
        normal: BasicBlockId(1),
        unwind: BasicBlockId(2),
        ty: MirType::None,
    };
    let result = instructions::translate_terminator(&ctx, &terminator);

    assert!(result.is_err());
    assert!(matches!(result, Err(CodegenError::InstructionTranslationError(_))));
}

#[rstest::rstest]
fn test_phi_node(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create values from different blocks
    let value1 = ValueId(0);
    let value2 = ValueId(1);
    let bool_val1 = ctx.context.bool_type().const_int(1, false);
    let bool_val2 = ctx.context.bool_type().const_int(0, false);

    ctx.set_value(value1, bool_val1.into());
    ctx.set_value(value2, bool_val2.into());

    // Create blocks
    let bb0 = ctx.context.append_basic_block(func, "bb0");
    let bb1 = ctx.context.append_basic_block(func, "bb1");
    let bb2 = ctx.context.append_basic_block(func, "bb2");

    ctx.set_block(BasicBlockId(0), bb0);
    ctx.set_block(BasicBlockId(1), bb1);
    ctx.set_block(BasicBlockId(2), bb2);
    ctx.builder.position_at_end(bb2);

    let phi_instr = MirInstr::Phi {
        incoming: vec![(BasicBlockId(0), value1), (BasicBlockId(1), value2)],
        ty: MirType::Bool,
    };
    let result = instructions::translate_instruction(&mut ctx, &phi_instr);

    assert!(result.is_ok());
    assert!(result.unwrap().is_some());
}

#[rstest::rstest]
fn test_raise_terminator(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create exception value
    let value_id = ValueId(0);
    let ptr_type = ctx.context.ptr_type(inkwell::AddressSpace::default());
    let ptr_val = ptr_type.const_null();

    ctx.set_value(value_id, ptr_val.into());

    // Create block
    let bb = ctx.context.append_basic_block(func, "bb0");

    ctx.builder.position_at_end(bb);

    let terminator = Terminator::Raise(value_id);
    let result = instructions::translate_terminator(&ctx, &terminator);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_return_terminator_void(#[by_ref] context: &Context) {
    let ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create block
    let bb = ctx.context.append_basic_block(func, "bb0");

    ctx.builder.position_at_end(bb);

    let terminator = Terminator::Return(None);
    let result = instructions::translate_terminator(&ctx, &terminator);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_return_terminator_with_value(#[by_ref] context: &Context) {
    let mut ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create a value to return
    let value_id = ValueId(0);
    let bool_val = ctx.context.bool_type().const_int(1, false);

    ctx.set_value(value_id, bool_val.into());

    // Create block
    let bb = ctx.context.append_basic_block(func, "bb0");

    ctx.builder.position_at_end(bb);

    let terminator = Terminator::Return(Some(value_id));
    let result = instructions::translate_terminator(&ctx, &terminator);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_unreachable_terminator(#[by_ref] context: &Context) {
    let ctx = context.with_runtime();
    let func = ctx.create_test_function("test_func");

    // Create block
    let bb = ctx.context.append_basic_block(func, "bb0");

    ctx.builder.position_at_end(bb);

    let terminator = Terminator::Unreachable;
    let result = instructions::translate_terminator(&ctx, &terminator);

    assert!(result.is_ok());
}
