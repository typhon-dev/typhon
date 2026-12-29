//! Tests for MIR instruction translation to LLVM IR.

#[path = "fixtures/context.rs"]
pub mod fixtures;

use std::f64;
use std::io::{self, Write as _};

use fixtures::{TestContext, context};
use inkwell::AddressSpace;
use inkwell::context::Context;
use typhon_codegen_llvm::instructions;
use typhon_mir::instr::{BinOpKind, LocalID, MIRConst, MIRInstr, ValueID};
use typhon_mir::types::MIRType;

#[rstest::rstest]
fn test_missing_local_error(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Try to load from a local that doesn't exist
    let instr = MIRInstr::Load { local: LocalID(999), ty: MIRType::Int };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert_eq!(result.unwrap_err().to_string(), "Local not found: LocalID(999)");
}

#[rstest::rstest]
fn test_missing_value_error(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Try to use a value that doesn't exist
    let instr = MIRInstr::IncRef(ValueID(999));
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert_eq!(result.unwrap_err().to_string(), "Value not found: ValueID(999)");
}

#[rstest::rstest]
#[case::add(BinOpKind::Add, MIRType::Int)]
#[case::div(BinOpKind::Div, MIRType::Int)]
#[case::eq(BinOpKind::Eq, MIRType::Bool)]
#[case::ge(BinOpKind::Ge, MIRType::Bool)]
#[case::gt(BinOpKind::Gt, MIRType::Bool)]
#[case::le(BinOpKind::Le, MIRType::Bool)]
#[case::lt(BinOpKind::Lt, MIRType::Bool)]
#[case::modulo(BinOpKind::Mod, MIRType::Int)]
#[case::mul(BinOpKind::Mul, MIRType::Int)]
#[case::ne(BinOpKind::Ne, MIRType::Bool)]
#[case::pow(BinOpKind::Pow, MIRType::Int)]
#[case::sub(BinOpKind::Sub, MIRType::Int)]
fn test_translate_binop(#[by_ref] context: &Context, #[case] op: BinOpKind, #[case] ty: MIRType) {
    let mut ctx = context.for_instructions();
    let lhs_id = ValueID(0);
    let rhs_id = ValueID(1);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let lhs_val = ptr_type.const_null();
    let rhs_val = ptr_type.const_null();

    ctx.set_value(lhs_id, lhs_val.into());
    ctx.set_value(rhs_id, rhs_val.into());

    let instr = MIRInstr::BinOp { op, lhs: lhs_id, rhs: rhs_id, ty };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());
}

#[rstest::rstest]
fn test_translate_const_bool_false(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MIRInstr::Const(MIRConst::Bool(false));
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());

    let llvm_value = value.unwrap();

    assert!(llvm_value.is_int_value());
}

#[rstest::rstest]
fn test_translate_const_bool_true(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MIRInstr::Const(MIRConst::Bool(true));
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());

    let llvm_value = value.unwrap();

    assert!(llvm_value.is_int_value());
}

#[rstest::rstest]
fn test_translate_const_float(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MIRInstr::Const(MIRConst::Float(f64::consts::PI));
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());

    // Should be a pointer to a boxed float object
    let llvm_value = value.unwrap();

    assert!(llvm_value.is_pointer_value());
}

#[rstest::rstest]
fn test_translate_const_int(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MIRInstr::Const(MIRConst::Int(42));
    let result = instructions::translate_instruction(&mut ctx, &instr);

    if let Err(e) = &result {
        writeln!(io::stderr(), "Error: {e:?}").expect("Failed to print translation error");
    }

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());

    // Should be a pointer to a boxed int object
    let llvm_value = value.unwrap();

    assert!(llvm_value.is_pointer_value());
}

#[rstest::rstest]
fn test_translate_const_none(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MIRInstr::Const(MIRConst::None);
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());

    // Should be a pointer to the None singleton
    let llvm_value = value.unwrap();

    assert!(llvm_value.is_pointer_value());
}

#[rstest::rstest]
fn test_translate_const_string(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MIRInstr::Const(MIRConst::Str("hello".to_string()));
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());

    // Should be a pointer to a boxed string object
    let llvm_value = value.unwrap();

    assert!(llvm_value.is_pointer_value());
}

#[rstest::rstest]
fn test_translate_decref(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Create a value
    let value_id = ValueID(0);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let val = ptr_type.const_null();

    ctx.set_value(value_id, val.into());

    // Translate decref instruction
    let instr = MIRInstr::DecRef(value_id);
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    // DecRef returns None
    assert!(value.is_none());
}

#[rstest::rstest]
fn test_translate_incref(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Create a value
    let value_id = ValueID(0);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let val = ptr_type.const_null();

    ctx.set_value(value_id, val.into());

    // Translate incref instruction
    let instr = MIRInstr::IncRef(value_id);
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    // IncRef returns None
    assert!(value.is_none());
}

#[rstest::rstest]
fn test_translate_load(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Create a local variable (alloca) and store a value in it
    let local_id = LocalID(0);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let alloca = ctx.builder.build_alloca(ptr_type, "local").unwrap();

    ctx.locals.insert(local_id, alloca);

    // Store a value
    let int_val = ctx.context.i64_type().const_int(42, false);

    ctx.builder.build_store(alloca, int_val).unwrap();

    // Translate load instruction
    let instr = MIRInstr::Load { local: local_id, ty: MIRType::Int };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());
}

#[rstest::rstest]
fn test_translate_store(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Create a local variable (alloca)
    let local_id = LocalID(0);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let alloca = ctx.builder.build_alloca(ptr_type, "local").unwrap();

    ctx.locals.insert(local_id, alloca);

    // Create a value to store
    let value_id = ValueID(0);
    let int_val = ctx.context.i64_type().const_int(42, false);

    ctx.set_value(value_id, int_val.into());

    // Translate store instruction
    let instr = MIRInstr::Store { local: local_id, value: value_id };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    // Store returns None
    assert!(value.is_none());
}

#[rstest::rstest]
fn test_unresolved_callee(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MIRInstr::Call { callee: ValueID(0), args: vec![], ty: MIRType::Void };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_err());
}

#[rstest::rstest]
fn test_unsupported_instruction(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MIRInstr::SetCapture { closure: ValueID(2), index: 3, value: ValueID(5) };
    let error = instructions::translate_instruction(&mut ctx, &instr).unwrap_err();

    assert_eq!(
        error.to_string(),
        "Instruction translation failed: Unsupported instruction: SetCapture { closure: ValueID(2), index: 3, value: ValueID(5) }"
    );
}
