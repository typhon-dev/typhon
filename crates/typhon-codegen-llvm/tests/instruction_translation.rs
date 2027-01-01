//! Tests for MIR instruction translation to LLVM IR.

#[path = "fixtures/context.rs"]
pub mod fixtures;

use std::f64;
use std::io::{self, Write as _};

use fixtures::{TestContext, context};
use inkwell::AddressSpace;
use inkwell::context::Context;
use inkwell::values::BasicValue;
use typhon_codegen_llvm::{instructions, object_layout};
use typhon_mir::instr::{BinOpKind, LocalId, MirConst, MirOp, UnOpKind, ValueId};
use typhon_mir::types::MirType;

#[rstest::rstest]
fn boxed_negation_reuses_call_result(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let callee = ValueId(2);
    let operand = ValueId(9);
    let call = MirOp::Call { callee, args: vec![], ty: MirType::Int };

    ctx.set_value(callee, context.ptr_type(AddressSpace::default()).const_null().into());

    let value = instructions::translate_instruction(&mut ctx, &call).unwrap().unwrap();

    ctx.set_value(operand, value);

    let negation = MirOp::UnOp { op: UnOpKind::Neg, operand, ty: MirType::Int };
    let result = instructions::translate_instruction(&mut ctx, &negation).unwrap().unwrap();
    let subtraction = result.as_instruction_value().unwrap();
    let ir = ctx.module.print_to_string().to_string();

    assert_eq!(ir.matches("call ptr @typhon_call(").count(), 1);
    assert_eq!(ir.matches("call ptr @typhon_int_new(i64 0)").count(), 1);
    assert_eq!(ir.matches("call ptr @typhon_sub(").count(), 1);
    assert_eq!(subtraction.get_operand(1).unwrap().value(), Some(value));
}

#[rstest::rstest]
#[case::float(MirType::Float)]
#[case::opaque(MirType::Object { type_id: None })]
fn rejects_non_integer_negation(#[by_ref] context: &Context, #[case] ty: MirType) {
    let mut ctx = context.for_instructions();
    let operand = ValueId(9);

    ctx.set_value(operand, context.ptr_type(AddressSpace::default()).const_null().into());

    let negation = MirOp::UnOp { op: UnOpKind::Neg, operand, ty };

    assert!(instructions::translate_instruction(&mut ctx, &negation).is_err());
    assert!(!ctx.module.print_to_string().to_string().contains("call ptr @typhon_sub("));
}

#[rstest::rstest]
fn rejects_unboxed_negation_operand(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let operand = ValueId(1);

    ctx.set_value(operand, context.bool_type().const_zero().into());

    let negation = MirOp::UnOp { op: UnOpKind::Neg, operand, ty: MirType::Int };
    let error = instructions::translate_instruction(&mut ctx, &negation).unwrap_err();

    assert!(error.to_string().contains("expected ptr, got \"i1\""), "{error}");
    assert!(!ctx.module.print_to_string().to_string().contains("call ptr @typhon_int_new("));
}

#[rstest::rstest]
#[case::void_effect(MirType::Void, false)]
#[case::none_value(MirType::None, true)]
fn test_call_result(#[by_ref] context: &Context, #[case] ty: MirType, #[case] has_result: bool) {
    let mut ctx = context.for_instructions();
    let callee = ValueId(12);
    let instr = MirOp::Call { callee, args: vec![], ty };

    ctx.set_value(callee, context.ptr_type(AddressSpace::default()).const_null().into());

    let result = instructions::translate_instruction(&mut ctx, &instr).unwrap();

    assert!(ctx.module.print_to_string().to_string().contains("call ptr @typhon_call("));
    assert_eq!(result.is_some(), has_result);
}

#[rstest::rstest]
fn test_missing_local_error(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Try to load from a local that doesn't exist
    let instr = MirOp::Load { local: LocalId(999), ty: MirType::Int };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert_eq!(result.unwrap_err().to_string(), "Local not found: LocalID(999)");
}

#[rstest::rstest]
fn test_missing_value_error(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Try to use a value that doesn't exist
    let instr = MirOp::IncRef(ValueId(999));
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert_eq!(result.unwrap_err().to_string(), "Value not found: ValueID(999)");
}

#[rstest::rstest]
#[case::add(BinOpKind::Add, MirType::Int)]
#[case::div(BinOpKind::Div, MirType::Int)]
#[case::eq(BinOpKind::Eq, MirType::Bool)]
#[case::ge(BinOpKind::Ge, MirType::Bool)]
#[case::gt(BinOpKind::Gt, MirType::Bool)]
#[case::le(BinOpKind::Le, MirType::Bool)]
#[case::lt(BinOpKind::Lt, MirType::Bool)]
#[case::modulo(BinOpKind::Mod, MirType::Int)]
#[case::mul(BinOpKind::Mul, MirType::Int)]
#[case::ne(BinOpKind::Ne, MirType::Bool)]
#[case::pow(BinOpKind::Pow, MirType::Int)]
#[case::sub(BinOpKind::Sub, MirType::Int)]
fn test_translate_binop(#[by_ref] context: &Context, #[case] op: BinOpKind, #[case] ty: MirType) {
    let mut ctx = context.for_instructions();
    let lhs_id = ValueId(0);
    let rhs_id = ValueId(1);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let lhs_val = ptr_type.const_null();
    let rhs_val = ptr_type.const_null();

    ctx.set_value(lhs_id, lhs_val.into());
    ctx.set_value(rhs_id, rhs_val.into());

    let instr = MirOp::BinOp { op, lhs: lhs_id, rhs: rhs_id, ty };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());
}

#[rstest::rstest]
fn test_translate_const_bool_false(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MirOp::Const(MirConst::Bool(false));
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
    let instr = MirOp::Const(MirConst::Bool(true));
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
    let instr = MirOp::Const(MirConst::Float(f64::consts::PI));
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
    let instr = MirOp::Const(MirConst::Int(42));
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
    let instr = MirOp::Const(MirConst::None);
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
    let instr = MirOp::Const(MirConst::Str("hello".to_string()));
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
    let value_id = ValueId(0);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let val = ptr_type.const_null();

    ctx.set_value(value_id, val.into());

    // Translate decref instruction
    let instr = MirOp::DecRef(value_id);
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
    let value_id = ValueId(0);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let val = ptr_type.const_null();

    ctx.set_value(value_id, val.into());

    // Translate incref instruction
    let instr = MirOp::IncRef(value_id);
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
    let local_id = LocalId(0);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let alloca = ctx.builder.build_alloca(ptr_type, "local").unwrap();

    ctx.locals.insert(local_id, alloca);

    // Store a value
    let int_val = instructions::translate_instruction(&mut ctx, &MirOp::Const(MirConst::Int(42)))
        .unwrap()
        .unwrap();

    ctx.builder.build_store(alloca, int_val).unwrap();

    object_layout::declare_object_types(&mut ctx);

    // Translate load instruction
    let instr = MirOp::Load { local: local_id, ty: MirType::Int };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    assert!(value.is_some());
}

#[rstest::rstest]
fn test_translate_store(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();

    // Create a local variable (alloca)
    let local_id = LocalId(0);
    let ptr_type = ctx.context.ptr_type(AddressSpace::default());
    let alloca = ctx.builder.build_alloca(ptr_type, "local").unwrap();

    ctx.locals.insert(local_id, alloca);

    // Create a value to store
    let value_id = ValueId(0);
    let int_val = instructions::translate_instruction(&mut ctx, &MirOp::Const(MirConst::Int(42)))
        .unwrap()
        .unwrap();

    ctx.set_value(value_id, int_val);

    // Translate store instruction
    let instr = MirOp::Store { local: local_id, value: value_id };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok());

    let value = result.unwrap();

    // Store returns None
    assert!(value.is_none());
}

#[rstest::rstest]
fn test_unresolved_callee(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MirOp::Call { callee: ValueId(0), args: vec![], ty: MirType::Void };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_err());
}

#[rstest::rstest]
fn test_unsupported_instruction(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions();
    let instr = MirOp::SetCapture { closure: ValueId(2), index: 3, value: ValueId(5) };
    let error = instructions::translate_instruction(&mut ctx, &instr).unwrap_err();

    assert_eq!(
        error.to_string(),
        "Instruction translation failed: Unsupported instruction: SetCapture { closure: ValueID(2), index: 3, value: ValueID(5) }"
    );
}
