//! MIR instruction to LLVM IR translation.
//!
//! This module handles translating individual MIR instructions to LLVM IR instructions.
//! Each MIR instruction type is mapped to corresponding LLVM operations or runtime function calls.

use inkwell::types::BasicTypeEnum;
use inkwell::values::{BasicValue, BasicValueEnum, PhiValue, PointerValue};
use inkwell::{AddressSpace, IntPredicate};
use typhon_mir::instr::{
    BasicBlockId,
    BinOpKind,
    LocalId,
    MirConst,
    MirOp,
    Terminator,
    UnOpKind,
    ValueId,
};
use typhon_mir::types::MirType;

use crate::context::CodegenContext;
use crate::error::{CodegenError, CodegenResult};
use crate::types;

/// Connect a phi only after its incoming definitions are available.
pub(crate) fn add_phi_incoming<'ctx>(
    ctx: &CodegenContext<'ctx>,
    phi: PhiValue<'ctx>,
    incoming: &[(BasicBlockId, ValueId)],
) -> CodegenResult<()> {
    for (block_id, value_id) in incoming {
        let block = ctx.get_block(*block_id)?;
        let value = ctx.get_value(*value_id)?;
        let expected = phi.as_basic_value().get_type();
        let actual = value.get_type();

        if actual != expected {
            return Err(CodegenError::InstructionTranslationError(format!(
                "phi input {value_id:?} from {block_id:?}: expected {expected}, got {actual}"
            )));
        }

        phi.add_incoming(&[(&value, block)]);
    }

    Ok(())
}

/// Create a phi at the current insertion point without resolving its incoming edges.
pub(crate) fn create_phi<'ctx>(
    ctx: &CodegenContext<'ctx>,
    ty: &MirType,
) -> CodegenResult<PhiValue<'ctx>> {
    let phi_type = types::translate_type(ctx, ty)?;

    ctx.builder
        .build_phi(phi_type, "phi")
        .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))
}

/// Call a runtime operation on already evaluated operands. Comparisons return `i1`;
/// arithmetic returns a boxed value.
fn translate_binop<'ctx>(
    ctx: &CodegenContext<'ctx>,
    op: BinOpKind,
    lhs: BasicValueEnum<'ctx>,
    rhs: BasicValueEnum<'ctx>,
) -> CodegenResult<BasicValueEnum<'ctx>> {
    let (fn_name, call_name) = match op {
        // Arithmetic operations
        BinOpKind::Add => ("typhon_add", "add"),
        BinOpKind::Sub => ("typhon_sub", "sub"),
        BinOpKind::Mul => ("typhon_mul", "mul"),
        BinOpKind::Div => ("typhon_div", "div"),
        BinOpKind::Mod => ("typhon_mod", "mod"),
        BinOpKind::Pow => ("typhon_pow", "pow"),

        // Comparison operations
        BinOpKind::Eq => ("typhon_eq", "eq"),
        BinOpKind::Ne => ("typhon_ne", "ne"),
        BinOpKind::Lt => ("typhon_lt", "lt"),
        BinOpKind::Le => ("typhon_le", "le"),
        BinOpKind::Gt => ("typhon_gt", "gt"),
        BinOpKind::Ge => ("typhon_ge", "ge"),

        // Not yet implemented
        _ => {
            return Err(CodegenError::InstructionTranslationError(format!(
                "Unsupported binary operation: {op:?}"
            )));
        }
    };
    let fn_val = ctx.get_runtime_function(fn_name)?;
    let call_site = ctx
        .builder
        .build_call(fn_val, &[lhs.into(), rhs.into()], call_name)
        .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

    call_site.try_as_basic_value().basic().ok_or_else(|| {
        CodegenError::InstructionTranslationError(format!("{fn_name} call didn't return value"))
    })
}

/// Resolve operands once before emitting a boxed operation.
fn translate_boxed_operation<'ctx>(
    ctx: &CodegenContext<'ctx>,
    operation: &MirOp,
) -> CodegenResult<BasicValueEnum<'ctx>> {
    match *operation {
        MirOp::BinOp { op, lhs, rhs, .. } => {
            translate_binop(ctx, op, ctx.get_value(lhs)?, ctx.get_value(rhs)?)
        }
        MirOp::UnOp { op: UnOpKind::Neg, operand, ty: MirType::Int } => {
            let value = ctx.get_value(operand)?;

            if value.get_type() != ctx.context.ptr_type(AddressSpace::default()).into() {
                return Err(CodegenError::InstructionTranslationError(format!(
                    "integer negation operand {operand:?}: expected ptr, got {}",
                    value.get_type()
                )));
            }

            // Subtraction from zero is not equivalent to negation for floats or custom objects.
            let zero = translate_const(ctx, &MirConst::Int(0))?;

            translate_binop(ctx, BinOpKind::Sub, zero, value)
        }
        _ => Err(CodegenError::InstructionTranslationError(format!(
            "Unsupported instruction: {operation:?}"
        ))),
    }
}

/// Translate a constant value to LLVM IR.
///
/// This function handles constant value creation, either as direct LLVM constants
/// (for booleans) or by calling runtime functions to create boxed objects
/// (for integers, floats, strings, and None).
///
/// ## Arguments
///
/// - `ctx` - Code generation context
/// - `const_val` - MIR constant value
///
/// ## Returns
///
/// The LLVM value representing the constant.
///
/// ## Errors
///
/// Returns an error if:
/// - Runtime function call fails
/// - LLVM value creation fails
///
/// ## Constant Translation
///
/// - `Bool(b)` → Direct `i1` constant
/// - `Int(n)` → Direct `i64` for a proven native entry, otherwise call `typhon_int_new`
/// - `Float(f)` → Call `typhon_float_new(f64)` to create boxed float
/// - `Str(s)` → Call `typhon_str_new(ptr, len)` to create boxed string
/// - `None` → Empty struct for a native entry, otherwise the runtime singleton
fn translate_const<'ctx>(
    ctx: &CodegenContext<'ctx>,
    const_val: &MirConst,
) -> CodegenResult<BasicValueEnum<'ctx>> {
    match const_val {
        MirConst::Bool(b) => {
            let bool_val = ctx.context.bool_type().const_int(u64::from(*b), false);

            Ok(bool_val.as_basic_value_enum())
        }

        MirConst::Int(n) => {
            let i64_val = ctx.context.i64_type().const_int((*n).cast_unsigned(), true);

            if ctx.uses_unboxed_integers() {
                return Ok(i64_val.into());
            }

            let fn_val = ctx.get_runtime_function("typhon_int_new")?;
            let call_site = ctx
                .builder
                .build_call(fn_val, &[i64_val.into()], "int_new")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError(
                    "typhon_int_new call didn't return value".to_string(),
                )
            })
        }

        MirConst::Float(f) => {
            let f64_val = ctx.context.f64_type().const_float(*f);
            let fn_val = ctx.get_runtime_function("typhon_float_new")?;
            let call_site = ctx
                .builder
                .build_call(fn_val, &[f64_val.into()], "float_new")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError(
                    "typhon_float_new call didn't return value".to_string(),
                )
            })
        }

        MirConst::Str(s) => {
            // Create a global string constant
            let string_val = ctx
                .builder
                .build_global_string_ptr(s, "str_const")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
            let len_val = ctx.context.i64_type().const_int(s.len() as u64, false);
            let fn_val = ctx.get_runtime_function("typhon_str_new")?;
            let call_site = ctx
                .builder
                .build_call(
                    fn_val,
                    &[string_val.as_pointer_value().into(), len_val.into()],
                    "str_new",
                )
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError(
                    "typhon_str_new call didn't return value".to_string(),
                )
            })
        }

        MirConst::None => {
            if let Some(BasicTypeEnum::StructType(unit)) = ctx.type_cache.get(&MirType::None) {
                return Ok(unit.const_zero().into());
            }

            let fn_val = ctx.get_runtime_function("typhon_none_get")?;
            let call_site = ctx
                .builder
                .build_call(fn_val, &[], "none_get")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError(
                    "typhon_none_get call didn't return value".to_string(),
                )
            })
        }
    }
}

/// Translate a MIR instruction to LLVM IR.
///
/// This function converts a single MIR instruction into LLVM IR instructions.
/// Instructions that produce values return `Some(value)`, while instructions
/// that only have side effects (like Store, `IncRef`, `DecRef`) return `None`.
///
/// ## Supported Instructions
///
/// - **Constants**: Bool, Int, Float, Str, None
/// - **Memory Operations**: Load, Store
/// - **Arithmetic**: Add, Sub, Mul, Div, Mod, Pow, integer Neg
/// - **Comparison**: Eq, Ne, Lt, Le, Gt, Ge
/// - **Memory Management**: `IncRef`, `DecRef`
///
/// ## Arguments
///
/// - `ctx` - Code generation context
/// - `instr` - MIR operation to translate
///
/// ## Returns
///
/// - `Ok(Some(value))` if the instruction produces a value
/// - `Ok(None)` if the instruction is a statement with no value
///
/// ## Errors
///
/// Returns an error if:
/// - Referenced values or locals are not found
/// - LLVM instruction building fails
/// - Runtime function is not declared
/// - Instruction type is not yet supported
///
/// ## Example
///
/// ```rust
/// # use inkwell::context::Context;
/// # use typhon_codegen_llvm::context::CodegenContext;
/// # let llvm = Context::create();
/// # let mut ctx = CodegenContext::new(&llvm, llvm.create_module("demo"), llvm.create_builder());
/// use typhon_codegen_llvm::instructions::translate_instruction;
/// use typhon_mir::instr::{MirConst, MirOp, ValueId};
/// let instr = MirOp::Const(MirConst::Bool(true));
/// if let Some(value) = translate_instruction(&mut ctx, &instr)? {
///     ctx.set_value(ValueId(0), value);
/// }
/// assert!(ctx.get_value(ValueId(0))?.is_int_value());
/// # Ok::<(), typhon_codegen_llvm::error::CodegenError>(())
/// ```
pub fn translate_instruction<'ctx>(
    ctx: &mut CodegenContext<'ctx>,
    instr: &MirOp,
) -> CodegenResult<Option<BasicValueEnum<'ctx>>> {
    match instr {
        MirOp::Const(const_val) => translate_const(ctx, const_val).map(Some),
        MirOp::BinOp { .. } | MirOp::UnOp { .. } if ctx.uses_unboxed_integers() => {
            translate_native_operation(ctx, instr).map(Some)
        }
        MirOp::BinOp { .. } | MirOp::UnOp { .. } => translate_boxed_operation(ctx, instr).map(Some),
        MirOp::Load { local, ty } => {
            let alloca = ctx.get_local(*local)?;
            let load_type = types::translate_type(ctx, ty)?;

            validate_local(alloca, *local, "load", load_type)?;

            let loaded = ctx
                .builder
                .build_load(load_type, alloca, "load")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(Some(loaded))
        }
        MirOp::Store { local, value } => {
            let alloca = ctx.get_local(*local)?;
            let val = ctx.get_value(*value)?;

            validate_local(alloca, *local, "store", val.get_type())?;

            ctx.builder
                .build_store(alloca, val)
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(None)
        }
        MirOp::IncRef(value_id) => {
            let val = ctx.get_value(*value_id)?;
            let fn_val = ctx.get_runtime_function("typhon_incref")?;

            ctx.builder
                .build_call(fn_val, &[val.into()], "incref")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(None)
        }
        MirOp::DecRef(value_id) => {
            let val = ctx.get_value(*value_id)?;
            let fn_val = ctx.get_runtime_function("typhon_decref")?;

            ctx.builder
                .build_call(fn_val, &[val.into()], "decref")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(None)
        }
        MirOp::Phi { incoming, ty } => {
            let phi = create_phi(ctx, ty)?;

            add_phi_incoming(ctx, phi, incoming)?;

            Ok(Some(phi.as_basic_value()))
        }
        MirOp::Call { callee, args, ty: _ } => {
            let callee_val = ctx.get_value(*callee)?;

            // Build args array for runtime call
            let ptr_type = ctx.context.ptr_type(AddressSpace::default());
            #[expect(
                clippy::cast_possible_truncation,
                reason = "Preserve the existing 32-bit LLVM argument-array length."
            )]
            let args_array_type = ptr_type.array_type(args.len() as u32);
            let args_alloca = ctx
                .builder
                .build_alloca(args_array_type, "args_array")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            // Store each argument into the array
            for (i, arg_id) in args.iter().enumerate() {
                let arg_val = ctx.get_value(*arg_id)?;

                if arg_val.get_type() != ptr_type.into() {
                    return Err(CodegenError::InstructionTranslationError(format!(
                        "typhon_call argument {i} ({arg_id:?}): expected ptr, got {}",
                        arg_val.get_type()
                    )));
                }

                let i32_const = ctx.context.i32_type().const_int(i as u64, false);
                #[expect(
                    unsafe_code,
                    reason = "Inkwell requires unsafe for this in-bounds GEP into the allocated argument array."
                )]
                // SAFETY: GEP indices are valid - zero for array, i for element.
                let gep = unsafe {
                    ctx.builder.build_in_bounds_gep(
                        args_array_type,
                        args_alloca,
                        &[ctx.context.i32_type().const_zero(), i32_const],
                        &format!("arg_{i}"),
                    )
                }
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

                ctx.builder
                    .build_store(gep, arg_val)
                    .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
            }

            // Call typhon_call runtime function
            let num_args = ctx.context.i64_type().const_int(args.len() as u64, false);
            let fn_val = ctx.get_runtime_function("typhon_call")?;
            let call_site = ctx
                .builder
                .build_call(
                    fn_val,
                    &[callee_val.into(), args_alloca.into(), num_args.into()],
                    "call",
                )
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            // The runtime ABI returns a pointer even when MIR discards the result.
            if !instr.produces_value() {
                return Ok(None);
            }

            let result = call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError(
                    "typhon_call didn't return value".to_string(),
                )
            })?;

            Ok(Some(result))
        }
        MirOp::GetAttr { object, attr, ty: _ } => {
            // Get object value
            let obj_val = ctx.get_value(*object)?;

            // Create string constant for attribute name
            let name_str = ctx
                .builder
                .build_global_string_ptr(attr, "attr_name")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            // Call runtime function
            let fn_val = ctx.get_runtime_function("typhon_getattr")?;
            let call_site = ctx
                .builder
                .build_call(
                    fn_val,
                    &[obj_val.into(), name_str.as_pointer_value().into()],
                    "getattr",
                )
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(Some(call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError("GetAttr didn't return value".to_string())
            })?))
        }
        MirOp::SetAttr { object, attr, value } => {
            let obj_val = ctx.get_value(*object)?;
            let value_val = ctx.get_value(*value)?;
            let name_str = ctx
                .builder
                .build_global_string_ptr(attr, "attr_name")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
            let fn_val = ctx.get_runtime_function("typhon_setattr")?;

            ctx.builder
                .build_call(
                    fn_val,
                    &[obj_val.into(), name_str.as_pointer_value().into(), value_val.into()],
                    "setattr",
                )
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(None) // SetAttr is void
        }
        MirOp::GetItem { object, key, ty: _ } => {
            let obj_val = ctx.get_value(*object)?;
            let key_val = ctx.get_value(*key)?;
            let fn_val = ctx.get_runtime_function("typhon_getitem")?;
            let call_site = ctx
                .builder
                .build_call(fn_val, &[obj_val.into(), key_val.into()], "getitem")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(Some(call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError("GetItem didn't return value".to_string())
            })?))
        }
        MirOp::SetItem { object, key, value } => {
            let obj_val = ctx.get_value(*object)?;
            let key_val = ctx.get_value(*key)?;
            let value_val = ctx.get_value(*value)?;
            let fn_val = ctx.get_runtime_function("typhon_setitem")?;

            ctx.builder
                .build_call(fn_val, &[obj_val.into(), key_val.into(), value_val.into()], "setitem")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(None) // SetItem is void
        }
        MirOp::InstanceOf { object, type_id } => {
            let obj_val = ctx.get_value(*object)?;

            // TODO: Retrieve the actual type object
            // For now, treat TypeId as an integer that can be converted to a pointer
            let type_val = ctx
                .context
                .i64_type()
                .const_int(*type_id as u64, false)
                .const_to_pointer(ctx.context.ptr_type(AddressSpace::default()));
            let fn_val = ctx.get_runtime_function("typhon_isinstance")?;
            let call_site = ctx
                .builder
                .build_call(fn_val, &[obj_val.into(), type_val.into()], "isinstance")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(Some(call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError(
                    "InstanceOf didn't return value".to_string(),
                )
            })?))
        }
        MirOp::Cast { value, target_ty: _ } => {
            let obj_val = ctx.get_value(*value)?;

            // TODO: Retrieve the actual type object
            // For cast, we need the target type as a runtime object
            // For now, use a null pointer as placeholder
            let type_val = ctx.context.ptr_type(AddressSpace::default()).const_null();
            let fn_val = ctx.get_runtime_function("typhon_cast")?;
            let call_site = ctx
                .builder
                .build_call(fn_val, &[obj_val.into(), type_val.into()], "cast")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

            Ok(Some(call_site.try_as_basic_value().basic().ok_or_else(|| {
                CodegenError::InstructionTranslationError("Cast didn't return value".to_string())
            })?))
        }
        _ => Err(CodegenError::InstructionTranslationError(format!(
            "Unsupported instruction: {instr:?}"
        ))),
    }
}

/// Use the ordinary instruction stream, including real loads and stores, after validation.
fn translate_native_operation<'ctx>(
    ctx: &CodegenContext<'ctx>,
    operation: &MirOp,
) -> CodegenResult<BasicValueEnum<'ctx>> {
    let integer = |id: ValueId| match ctx.get_value(id)? {
        BasicValueEnum::IntValue(value) if value.get_type() == ctx.context.i64_type() => Ok(value),
        _ => Err(CodegenError::InvalidFunction("invalid native integer operand".to_owned())),
    };
    let result = match *operation {
        MirOp::UnOp { op: UnOpKind::Neg, operand, ty: MirType::Int } => {
            ctx.builder.build_int_neg(integer(operand)?, "neg")
        }
        MirOp::BinOp { lhs, op: BinOpKind::Add, rhs, ty: MirType::Int } => {
            ctx.builder.build_int_add(integer(lhs)?, integer(rhs)?, "add")
        }
        MirOp::BinOp { lhs, op: BinOpKind::Sub, rhs, ty: MirType::Int } => {
            ctx.builder.build_int_sub(integer(lhs)?, integer(rhs)?, "sub")
        }
        MirOp::BinOp { lhs, op, rhs, ty: MirType::Bool } => {
            let predicate = match op {
                BinOpKind::Eq => IntPredicate::EQ,
                BinOpKind::Ne => IntPredicate::NE,
                BinOpKind::Lt => IntPredicate::SLT,
                BinOpKind::Le => IntPredicate::SLE,
                BinOpKind::Gt => IntPredicate::SGT,
                BinOpKind::Ge => IntPredicate::SGE,
                _ => {
                    return Err(CodegenError::InvalidFunction(
                        "invalid native comparison".to_owned(),
                    ));
                }
            };

            ctx.builder.build_int_compare(predicate, integer(lhs)?, integer(rhs)?, "compare")
        }
        _ => return Err(CodegenError::InvalidFunction("invalid native operation".to_owned())),
    };

    result.map(Into::into).map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))
}

/// Translate a MIR terminator to LLVM IR.
///
/// Terminators control the flow between basic blocks and include returns,
/// branches, and exception handling. Each terminator ends a basic block and
/// determines where control flow continues.
///
/// ## Arguments
///
/// - `ctx` - Code generation context
/// - `terminator` - MIR terminator to translate
///
/// ## Returns
///
/// `Ok(())` if the terminator was translated successfully.
///
/// ## Errors
///
/// Returns an error if:
/// - Referenced values or blocks are not found
/// - LLVM instruction building fails
/// - Runtime function is not declared
/// - Terminator type is not yet supported
///
/// ## Supported Terminators
///
/// - `Return(Some(value))` - Return a value from the function
/// - `Return(None)` - Return void from the function
/// - `Branch(target)` - Unconditional branch to target block
/// - `CondBranch { condition, then_block, else_block }` - Conditional branch based on condition
/// - `Unreachable` - Marks unreachable code
/// - `Raise(exception)` - Raise an exception and mark code as unreachable
/// - `Invoke` - Not yet implemented, returns error
pub fn translate_terminator(
    ctx: &CodegenContext<'_>,
    terminator: &Terminator,
) -> CodegenResult<()> {
    match terminator {
        Terminator::Return(Some(value_id)) => {
            let return_val = ctx.get_value(*value_id)?;

            ctx.builder
                .build_return(Some(&return_val))
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
        }
        Terminator::Return(None) => {
            ctx.builder
                .build_return(None)
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
        }
        Terminator::Branch(target_block) => {
            let target = ctx.get_block(*target_block)?;

            ctx.builder
                .build_unconditional_branch(target)
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
        }
        Terminator::CondBranch { condition, then_block, else_block } => {
            let cond_val = ctx.get_value(*condition)?;
            let then_bb = ctx.get_block(*then_block)?;
            let else_bb = ctx.get_block(*else_block)?;

            // Convert to i1 if needed
            let cond_i1 = if cond_val.get_type() == ctx.context.bool_type().into() {
                cond_val.into_int_value()
            } else if ctx.uses_unboxed_integers()
                && cond_val.get_type() == ctx.context.i64_type().into()
            {
                ctx.builder
                    .build_int_compare(
                        IntPredicate::NE,
                        cond_val.into_int_value(),
                        ctx.context.i64_type().const_zero(),
                        "truthy",
                    )
                    .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?
            } else {
                // Call runtime to convert object to bool
                let fn_val = ctx.get_runtime_function("typhon_is_truthy")?;
                let call_site = ctx
                    .builder
                    .build_call(fn_val, &[cond_val.into()], "is_truthy")
                    .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;

                call_site
                    .try_as_basic_value()
                    .basic()
                    .ok_or_else(|| {
                        CodegenError::InstructionTranslationError(
                            "typhon_is_truthy didn't return value".to_string(),
                        )
                    })?
                    .into_int_value()
            };

            ctx.builder
                .build_conditional_branch(cond_i1, then_bb, else_bb)
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
        }
        Terminator::Unreachable => {
            ctx.builder
                .build_unreachable()
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
        }
        Terminator::Raise(exception) => {
            let exc_val = ctx.get_value(*exception)?;
            let fn_val = ctx.get_runtime_function("typhon_raise")?;

            ctx.builder
                .build_call(fn_val, &[exc_val.into()], "raise")
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
            ctx.builder
                .build_unreachable()
                .map_err(|err| CodegenError::InstructionTranslationError(err.to_string()))?;
        }
        Terminator::Invoke { .. } => {
            return Err(CodegenError::InstructionTranslationError(
                "Invoke terminator not yet implemented".to_string(),
            ));
        }
    }

    Ok(())
}

/// Opaque pointers do not encode the slot width, so check the alloca itself.
fn validate_local(
    slot: PointerValue<'_>,
    local: LocalId,
    operation: &str,
    access: BasicTypeEnum<'_>,
) -> CodegenResult<()> {
    let storage = slot
        .as_instruction_value()
        .and_then(|instruction| instruction.get_allocated_type().ok())
        .ok_or_else(|| {
            CodegenError::InstructionTranslationError(format!(
                "{operation} {local:?}: expected a stack allocation"
            ))
        })?;

    if storage != access {
        return Err(CodegenError::InstructionTranslationError(format!(
            "{operation} {local:?}: expected {storage} for local storage, got {access}"
        )));
    }

    Ok(())
}
