//! Explicit MIR definitions, cross-block uses and invalid references during LLVM translation.

#[path = "fixtures/compilation.rs"]
pub mod compilation;

#[path = "fixtures/context.rs"]
pub mod fixtures;

use compilation::{MirInputFixture, mir_input};
use fixtures::{TestContext, context};
use inkwell::context::Context;
use inkwell::values::{BasicValue, InstructionOpcode};
use typhon_codegen_llvm::error::CodegenError;
use typhon_codegen_llvm::functions;
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::instr::{BasicBlockId, BinOpKind, MirConst, MirInstr, MirOp, Terminator, ValueId};
use typhon_mir::types::MirType;

#[rstest::rstest]
fn test_cyclic_non_phi_dependencies(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut entry = mir_input.create_block(BasicBlockId(0));
    let mut next = mir_input.create_block(BasicBlockId(1));

    entry.instrs.push(MirInstr::effect(MirOp::IncRef(ValueId(8))));
    entry.instrs.push(MirInstr::value(ValueId(4), MirOp::Const(MirConst::Int(1))));
    entry.terminator = Terminator::Branch(next.id);
    next.instrs.push(MirInstr::value(ValueId(8), MirOp::Const(MirConst::Int(2))));
    next.terminator = Terminator::Return(Some(ValueId(4)));

    let mir = mir_input.function("cycle", MirType::Int, vec![entry, next]);
    let result = functions::generate_function(&mut ctx, &mir);

    assert!(matches!(result, Err(CodegenError::InvalidFunction(_))));
    assert!(ctx.values.is_empty());
}

#[rstest::rstest]
fn test_duplicate_definition(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut block = mir_input.create_block(BasicBlockId(0));

    block.instrs.push(MirInstr::value(ValueId(17), MirOp::Const(MirConst::Int(1))));
    block.instrs.push(MirInstr::value(ValueId(17), MirOp::Const(MirConst::Int(2))));
    block.terminator = Terminator::Return(Some(ValueId(17)));

    let mir = mir_input.function("duplicate", MirType::Int, vec![block]);
    let result = functions::generate_function(&mut ctx, &mir);

    assert!(matches!(result, Err(CodegenError::InvalidFunction(_))));
    assert!(ctx.values.is_empty());
}

#[rstest::rstest]
fn test_missing_operand(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut block = mir_input.create_block(BasicBlockId(0));

    block.instrs.push(MirInstr::value(ValueId(17), MirOp::Const(MirConst::Int(1))));
    block.terminator = Terminator::Return(Some(ValueId(99)));

    let mir = mir_input.function("missing", MirType::Int, vec![block]);
    let error = functions::generate_function(&mut ctx, &mir).unwrap_err();

    assert!(matches!(error, CodegenError::ValueNotFound(ValueId(99))));
    assert_eq!(error.to_string(), "Value not found: ValueID(99)");
    assert!(ctx.values.is_empty());
}

#[rstest::rstest]
fn test_phi_backedge(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut entry = mir_input.create_block(BasicBlockId(0));
    let mut header = mir_input.create_block(BasicBlockId(1));
    let mut body = mir_input.create_block(BasicBlockId(2));
    let mut exit = mir_input.create_block(BasicBlockId(3));

    entry.instrs.push(MirInstr::value(ValueId(10), MirOp::Const(MirConst::Bool(true))));
    entry.terminator = Terminator::Branch(header.id);
    header.instrs.push(MirInstr::value(ValueId(2), MirOp::Phi {
        incoming: vec![(entry.id, ValueId(10)), (body.id, ValueId(99))],
        ty: MirType::Bool,
    }));
    header.terminator =
        Terminator::CondBranch { condition: ValueId(2), then_block: body.id, else_block: exit.id };
    body.instrs.push(MirInstr::value(ValueId(99), MirOp::Const(MirConst::Bool(false))));
    body.terminator = Terminator::Branch(header.id);
    exit.terminator = Terminator::Return(Some(ValueId(2)));

    let mir = mir_input.function("backedge", MirType::Bool, vec![entry, header, body, exit]);
    let function = functions::generate_function(&mut ctx, &mir).unwrap();

    assert!(function.verify(true));
}

#[rstest::rstest]
fn test_phi_with_late_predecessor(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut entry = mir_input.create_block(BasicBlockId(0));
    let mut join = mir_input.create_block(BasicBlockId(1));
    let mut left = mir_input.create_block(BasicBlockId(2));
    let mut right = mir_input.create_block(BasicBlockId(3));

    entry.instrs.push(MirInstr::value(ValueId(8), MirOp::Const(MirConst::Bool(true))));
    entry.terminator =
        Terminator::CondBranch { condition: ValueId(8), then_block: left.id, else_block: right.id };
    left.instrs.push(MirInstr::value(ValueId(7), MirOp::Const(MirConst::Int(1))));
    left.terminator = Terminator::Branch(join.id);
    right.instrs.push(MirInstr::value(ValueId(6), MirOp::Const(MirConst::Int(2))));
    right.terminator = Terminator::Branch(join.id);
    join.instrs.push(MirInstr::value(ValueId(5), MirOp::Phi {
        incoming: vec![(left.id, ValueId(7)), (right.id, ValueId(6))],
        ty: MirType::Int,
    }));
    join.terminator = Terminator::Return(Some(ValueId(5)));

    let mir = mir_input.function("diamond", MirType::Int, vec![entry, join, left, right]);
    let function = functions::generate_function(&mut ctx, &mir).unwrap();

    assert!(function.verify(true));
}

#[rstest::rstest]
fn test_reordered_blocks(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut entry = mir_input.create_block(BasicBlockId(0));
    let mut exit = mir_input.create_block(BasicBlockId(1));
    let mut producer = mir_input.create_block(BasicBlockId(2));

    entry.terminator = Terminator::Branch(producer.id);
    producer.instrs.push(MirInstr::value(ValueId(91), MirOp::Const(MirConst::Int(42))));
    producer.terminator = Terminator::Branch(exit.id);
    exit.instrs.push(MirInstr::value(ValueId(4), MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: ValueId(91),
        rhs: ValueId(91),
        ty: MirType::Int,
    }));
    exit.terminator = Terminator::Return(Some(ValueId(4)));

    let mir = mir_input.function("reordered", MirType::Int, vec![entry, exit, producer]);
    let function = functions::generate_function(&mut ctx, &mir).unwrap();

    assert!(function.verify(true));
    assert_eq!(ctx.values.len(), 2);
    assert!(ctx.get_value(ValueId(91)).is_ok());
    assert!(ctx.get_value(ValueId(4)).is_ok());
    assert_eq!(function.get_basic_blocks()[1], ctx.get_block(BasicBlockId(1)).unwrap());
}

#[rstest::rstest]
fn test_sparse_ids_in_unreachable_block(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut entry = mir_input.create_block(BasicBlockId(0));
    let mut dead = mir_input.create_block(BasicBlockId(1));

    entry.terminator = Terminator::Return(None);
    dead.instrs.push(MirInstr::value(ValueId(72), MirOp::Const(MirConst::Bool(false))));
    dead.instrs.push(MirInstr::value(ValueId(3), MirOp::Const(MirConst::Bool(true))));
    dead.terminator = Terminator::Unreachable;

    let mir = mir_input.function("sparse", MirType::Void, vec![entry, dead]);
    let function = functions::generate_function(&mut ctx, &mir).unwrap();

    assert!(function.verify(true));
    assert_eq!(
        ctx.get_value(ValueId(72)).unwrap().into_int_value(),
        context.bool_type().const_zero()
    );
    assert_eq!(
        ctx.get_value(ValueId(3)).unwrap().into_int_value(),
        context.bool_type().const_all_ones()
    );
}

#[rstest::rstest]
fn test_unreachable_definition_after_use(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut entry = mir_input.create_block(BasicBlockId(0));
    let mut consumer = mir_input.create_block(BasicBlockId(1));
    let mut producer = mir_input.create_block(BasicBlockId(2));
    let result = ValueId(15);

    entry.terminator = Terminator::Return(None);
    producer.instrs.push(MirInstr::value(result, MirOp::Const(MirConst::Int(1))));
    producer.terminator = Terminator::Branch(consumer.id);
    consumer.instrs.push(MirInstr::effect(MirOp::IncRef(result)));
    consumer.terminator = Terminator::Return(None);

    let mir = mir_input.function("disconnected", MirType::Void, vec![entry, consumer, producer]);
    let function = functions::generate_function(&mut ctx, &mir).unwrap();

    assert!(function.verify(true));
    assert_eq!(function.get_basic_blocks()[1], ctx.get_block(BasicBlockId(1)).unwrap());
}

#[rstest::rstest]
fn test_value_ids_are_function_local(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut first = mir_input.create_block(BasicBlockId(0));
    let mut second = mir_input.create_block(BasicBlockId(0));
    let shared = ValueId(15);

    first.instrs.push(MirInstr::value(shared, MirOp::Const(MirConst::Int(1))));
    first.terminator = Terminator::Return(Some(shared));
    second.instrs.push(MirInstr::effect(MirOp::IncRef(shared)));
    second.instrs.push(MirInstr::value(shared, MirOp::Const(MirConst::Int(2))));
    second.terminator = Terminator::Return(Some(shared));

    let producer = mir_input.function("first", MirType::Int, vec![first]);
    let consumer = mir_input.function("second", MirType::Int, vec![second]);

    functions::generate_function(&mut ctx, &producer).unwrap();

    assert!(ctx.get_value(shared).is_ok());

    let result = functions::generate_function(&mut ctx, &consumer);

    assert!(matches!(result, Err(CodegenError::ValueNotFound(id)) if id == shared));
}

#[rstest::rstest]
fn test_value_ids_continue_across_blocks(#[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut builder = FunctionBuilder::new("across_blocks".to_string(), vec![], MirType::Int);
    let local = builder.allocate_local(Some("value".to_string()), MirType::Int, true);
    let entry = builder.create_block();
    let empty = builder.create_block();
    let exit = builder.create_block();

    builder.switch_to_block(entry);

    let initial = builder.emit_value(MirOp::Const(MirConst::Int(42)));

    builder.emit_effect(MirOp::Store { local, value: initial });

    builder.set_terminator(Terminator::Branch(empty));
    builder.switch_to_block(empty);
    builder.set_terminator(Terminator::Branch(exit));
    builder.switch_to_block(exit);

    let loaded = builder.emit_value(MirOp::Load { local, ty: MirType::Int });
    let sum = builder.emit_value(MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: initial,
        rhs: loaded,
        ty: MirType::Int,
    });

    builder.set_terminator(Terminator::Return(Some(sum)));

    // IDs are function-wide; neither block boundaries nor terminators allocate them.
    assert_eq!((initial, loaded, sum), (ValueId(0), ValueId(1), ValueId(2)));

    let mir_func = builder.build();
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
    assert!(ctx.module.verify().is_ok(), "Module verification failed");
    assert_eq!(mir_func.blocks[0].instrs[1].result(), None);
    assert_eq!(
        ctx.get_value(loaded).unwrap().as_instruction_value().unwrap().get_opcode(),
        InstructionOpcode::Load
    );
    assert_eq!(
        ctx.get_value(sum).unwrap().as_instruction_value().unwrap().get_opcode(),
        InstructionOpcode::Call
    );
}

#[rstest::rstest]
#[case::incref(1)]
#[case::store(2)]
#[case::decref(3)]
fn test_value_ids_skip_side_effects(#[by_ref] context: &Context, #[case] side_effect: usize) {
    let mut ctx = context.for_functions();
    let mut builder = FunctionBuilder::new("side_effects".to_string(), vec![], MirType::Int);
    let local = builder.allocate_local(Some("value".to_string()), MirType::Int, true);
    let entry = builder.create_block();

    builder.switch_to_block(entry);

    let initial = builder.emit_value(MirOp::Const(MirConst::Int(42)));

    builder.emit_effect(MirOp::IncRef(initial));
    builder.emit_effect(MirOp::Store { local, value: initial });
    builder.emit_effect(MirOp::DecRef(initial));

    let loaded = builder.emit_value(MirOp::Load { local, ty: MirType::Int });

    builder.set_terminator(Terminator::Return(Some(loaded)));

    assert_eq!(initial, ValueId(0));
    assert_eq!(loaded, ValueId(1));

    let mir_func = builder.build();
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
    assert!(ctx.module.verify().is_ok(), "Module verification failed");
    assert_eq!(mir_func.blocks[0].instrs[side_effect].result(), None);
    assert_eq!(ctx.values.len(), 2);
    assert_eq!(
        ctx.get_value(loaded).unwrap().as_instruction_value().unwrap().get_opcode(),
        InstructionOpcode::Load
    );
}
