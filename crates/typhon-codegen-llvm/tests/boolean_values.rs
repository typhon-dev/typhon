//! Boolean storage and operand selection at the MIR to LLVM boundary.

#[path = "fixtures/context.rs"]
pub mod fixtures;

use fixtures::{TestContext, context};
use inkwell::context::Context;
use inkwell::values::{AnyValue, PhiValue};
use typhon_codegen_llvm::error::CodegenError;
use typhon_codegen_llvm::functions;
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::instr::{BinOpKind, LocalId, MirConst, MirOp, Terminator};
use typhon_mir::types::MirType;

#[rstest::rstest]
#[case::eq(BinOpKind::Eq, 4, 4, true)]
#[case::ne(BinOpKind::Ne, 4, 4, false)]
#[case::lt(BinOpKind::Lt, i64::MIN, i64::MAX, true)]
#[case::le(BinOpKind::Le, -1, -1, true)]
#[case::gt(BinOpKind::Gt, -1, 0, false)]
#[case::ge(BinOpKind::Ge, 0, -1, true)]
fn native_comparisons_produce_booleans(
    #[by_ref] context: &Context,
    #[case] op: BinOpKind,
    #[case] left: i64,
    #[case] right: i64,
    #[case] expected: bool,
) {
    let mut ctx = context.for_functions();
    let mut builder = FunctionBuilder::new("compare".into(), vec![], MirType::Int);
    let entry = builder.create_block();

    builder.switch_to_block(entry);

    let lhs = builder.emit_value(MirOp::Const(MirConst::Int(left)));
    let rhs = builder.emit_value(MirOp::Const(MirConst::Int(right)));
    let comparison = builder.emit_value(MirOp::BinOp { lhs, op, rhs, ty: MirType::Bool });

    builder.set_terminator(Terminator::Return(Some(lhs)));
    functions::generate_function(&mut ctx, &builder.build()).unwrap();

    let result = ctx.get_value(comparison).unwrap().into_int_value();

    assert_eq!(result.get_type(), context.bool_type());
    assert_eq!(result.get_zero_extended_constant(), Some(u64::from(expected)));
}

#[rstest::rstest]
fn native_integer_condition_tests_the_entire_value(#[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let mut builder = FunctionBuilder::new("truth".into(), vec![], MirType::Int);
    let local = builder.allocate_local(None, MirType::Int, true);
    let entry = builder.create_block();
    let then_block = builder.create_block();
    let else_block = builder.create_block();

    builder.switch_to_block(entry);

    let wide = builder.emit_value(MirOp::Const(MirConst::Int(1 << 32)));

    builder.emit_effect(MirOp::Store { local, value: wide });

    let condition = builder.emit_value(MirOp::Load { local, ty: MirType::Int });

    builder.set_terminator(Terminator::CondBranch { condition, then_block, else_block });
    builder.switch_to_block(then_block);
    builder.set_terminator(Terminator::Return(Some(wide)));
    builder.switch_to_block(else_block);
    builder.set_terminator(Terminator::Return(Some(wide)));

    let function = functions::generate_function(&mut ctx, &builder.build()).unwrap();
    let ir = function.print_to_string().to_string();

    assert!(ir.contains("icmp ne i64"), "{ir}");
    assert!(!ir.contains("typhon_is_truthy"), "{ir}");
}

#[rstest::rstest]
fn test_bool_argument_cannot_fill_runtime_pointer_slot(#[by_ref] context: &Context) {
    let mut ctx = context.for_functions();
    let callback =
        MirType::Function { params: vec![MirType::Bool], return_type: Box::new(MirType::Void) };
    let params = vec![("callback".into(), callback.clone())];
    let mut builder = FunctionBuilder::new("call".into(), params, MirType::Void);
    let entry = builder.create_block();

    builder.switch_to_block(entry);

    let callee = builder.emit_value(MirOp::Load { local: LocalId(0), ty: callback });
    let argument = builder.emit_value(MirOp::Const(MirConst::Bool(true)));

    builder.emit_effect(MirOp::Call { callee, args: vec![argument], ty: MirType::Void });
    builder.set_terminator(Terminator::Return(None));

    let error = functions::generate_function(&mut ctx, &builder.build()).unwrap_err();

    assert!(error.to_string().contains("argument 0"), "{error}");
}

#[rstest::rstest]
#[case::pointer_load_from_bool(MirType::Bool, MirType::Int, "load")]
#[case::bool_load_from_pointer(MirType::Int, MirType::Bool, "load")]
#[case::pointer_store_into_bool(MirType::Bool, MirType::Int, "store")]
#[case::bool_store_into_pointer(MirType::Int, MirType::Bool, "store")]
fn test_incompatible_local_access(
    #[by_ref] context: &Context,
    #[case] storage: MirType,
    #[case] access: MirType,
    #[case] operation: &str,
) {
    let mut ctx = context.for_functions();
    let mut builder = FunctionBuilder::new("invalid".into(), vec![], MirType::Void);
    let local = builder.allocate_local(None, storage, true);
    let entry = builder.create_block();

    builder.switch_to_block(entry);

    if operation == "load" {
        builder.emit_value(MirOp::Load { local, ty: access });
    } else {
        let constant =
            if access == MirType::Bool { MirConst::Bool(true) } else { MirConst::Int(1) };
        let value = builder.emit_value(MirOp::Const(constant));

        builder.emit_effect(MirOp::Store { local, value });
    }

    builder.set_terminator(Terminator::Return(None));

    let error = functions::generate_function(&mut ctx, &builder.build()).unwrap_err();

    assert!(matches!(error, CodegenError::InstructionTranslationError(_)));

    for detail in [operation, "LocalID(0)", "i1", "ptr"] {
        assert!(error.to_string().contains(detail), "{error}");
    }
}

#[rstest::rstest]
#[case::bool_into_pointer(MirType::Int, MirConst::Bool(true))]
#[case::pointer_into_bool(MirType::Bool, MirConst::Int(1))]
fn test_mismatched_phi_input(
    #[by_ref] context: &Context,
    #[case] ty: MirType,
    #[case] constant: MirConst,
) {
    let mut ctx = context.for_functions();
    let mut builder = FunctionBuilder::new("mixed".into(), vec![], ty.clone());
    let entry = builder.create_block();
    let join = builder.create_block();

    builder.switch_to_block(entry);

    let value = builder.emit_value(MirOp::Const(constant));

    builder.set_terminator(Terminator::Branch(join));
    builder.switch_to_block(join);

    let result = builder.emit_value(MirOp::Phi { incoming: vec![(entry, value)], ty });

    builder.set_terminator(Terminator::Return(Some(result)));

    let error = functions::generate_function(&mut ctx, &builder.build()).unwrap_err();

    assert!(matches!(error, CodegenError::InstructionTranslationError(_)));

    for detail in ["phi", "ValueID(0)", "BasicBlockID(0)", "i1", "ptr"] {
        assert!(error.to_string().contains(detail), "{error}");
    }
}

#[rstest::rstest]
fn test_reused_local_id_has_function_specific_storage(#[by_ref] context: &Context) {
    let mut ctx = context.for_functions();

    for (name, ty) in [("first", MirType::Int), ("second", MirType::Bool)] {
        let mut builder = FunctionBuilder::new(name.into(), vec![], MirType::Void);
        let local = builder.allocate_local(None, ty.clone(), true);
        let entry = builder.create_block();

        builder.switch_to_block(entry);
        builder.emit_value(MirOp::Load { local, ty });
        builder.set_terminator(Terminator::Return(None));
        functions::generate_function(&mut ctx, &builder.build()).unwrap();
    }

    ctx.module.verify().unwrap();
}

#[rstest::rstest]
#[case::and(true, "label %bb1, label %bb2")]
#[case::or(false, "label %bb2, label %bb1")]
fn test_short_circuit_bool(
    #[by_ref] context: &Context,
    #[case] is_and: bool,
    #[case] targets: &str,
) {
    let mut ctx = context.for_functions();
    let callback = MirType::Function { params: vec![], return_type: Box::new(MirType::Void) };
    let params = vec![("lhs".into(), MirType::Bool), ("callback".into(), callback.clone())];
    let mut builder = FunctionBuilder::new("select_operand".into(), params, MirType::Bool);
    let local = builder.allocate_local(None, MirType::Bool, true);
    let entry = builder.create_block();
    let rhs = builder.create_block();
    let join = builder.create_block();
    let (then_block, else_block) = if is_and { (rhs, join) } else { (join, rhs) };

    builder.switch_to_block(entry);

    let left = builder.emit_value(MirOp::Load { local: LocalId(0), ty: MirType::Bool });

    builder.set_terminator(Terminator::CondBranch { condition: left, then_block, else_block });
    builder.switch_to_block(rhs);

    let callee = builder.emit_value(MirOp::Load { local: LocalId(1), ty: callback });

    builder.emit_effect(MirOp::Call { callee, args: vec![], ty: MirType::Void });

    let value = builder.emit_value(MirOp::Const(MirConst::Bool(!is_and)));

    builder.emit_effect(MirOp::Store { local, value });

    let right = builder.emit_value(MirOp::Load { local, ty: MirType::Bool });

    builder.set_terminator(Terminator::Branch(join));
    builder.switch_to_block(join);

    let result = builder
        .emit_value(MirOp::Phi { incoming: vec![(entry, left), (rhs, right)], ty: MirType::Bool });

    builder.set_terminator(Terminator::Return(Some(result)));

    let function = functions::generate_function(&mut ctx, &builder.build()).unwrap();
    let ir = function.print_to_string().to_string();
    let branch = ctx.get_block(entry).unwrap().get_terminator().unwrap();
    let phi =
        PhiValue::try_from(ctx.get_block(join).unwrap().get_first_instruction().unwrap()).unwrap();

    assert!(function.verify(true));
    assert_eq!(
        phi.get_incoming(0),
        Some((ctx.get_value(left).unwrap(), ctx.get_block(entry).unwrap()))
    );
    assert_eq!(
        phi.get_incoming(1),
        Some((ctx.get_value(right).unwrap(), ctx.get_block(rhs).unwrap()))
    );
    assert!(branch.print_to_string().to_string().contains(targets));
    assert!(!ir.contains("typhon_is_truthy"));
    assert_eq!(ir.matches("call ptr @typhon_call(").count(), 1);
    assert!(ctx.get_block(rhs).unwrap().get_instructions().any(|instruction| {
        instruction.print_to_string().to_string().contains("call ptr @typhon_call(")
    }));
    assert!(ir.contains("phi i1"));
    assert!(ir.contains("ret i1"));
}
