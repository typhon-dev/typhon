//! MIR function to LLVM function translation.
//!
//! This module handles translating MIR functions to LLVM functions, including:
//!
//! - Function signature translation (parameters and return type)
//! - Parameter setup with stack allocations
//! - Local variable allocation
//! - Basic block creation and instruction translation
//! - Function verification

use inkwell::builder::BuilderError;
use inkwell::module::Linkage;
use inkwell::types::{BasicMetadataTypeEnum, BasicType};
use inkwell::values::FunctionValue;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, LocalId};
use typhon_mir::types::MirType;

use crate::context::{CodegenContext, Representation};
use crate::error::{CodegenError, CodegenResult};
use crate::{blocks, native, types};

/// Allocates stack space for local variables.
///
/// This function allocates stack space for all local variables that are not parameters.
/// Parameters are already allocated in [`setup_parameters`], so they are skipped here.
///
/// Each local variable gets:
///
/// - Type translation from MIR type to LLVM type
/// - Stack allocation (`alloca`) with appropriate type
/// - Tracking in context for load/store operations
///
/// ## Arguments
///
/// - `ctx` - Mutable code generation context
/// - `mir_func` - MIR function containing local variable information
///
/// ## Returns
///
/// `Ok(())` if locals were allocated successfully.
///
/// ## Errors
///
/// Returns an error if:
///
/// - Type translation fails
/// - Stack allocation fails
///
/// ## Local Variable Indexing
///
/// Locals are indexed by their position in the `mir_func.locals` vector. The `LocalId`
/// values used throughout the function correspond to indices in this vector. Parameters
/// have already been allocated and tracked, so we skip any local that's already in the
/// context.
///
/// ## Example
///
/// ```rust,no_run
/// # use typhon_codegen_llvm::context::CodegenContext;
/// # use typhon_codegen_llvm::error::CodegenResult;
/// # use typhon_mir::function::MirFunction;
/// use typhon_codegen_llvm::functions;
/// # fn example(ctx: &mut CodegenContext<'_>, mir: &MirFunction) -> CodegenResult<()> {
/// let function = functions::translate_function_signature(ctx, mir)?;
/// typhon_codegen_llvm::blocks::create_basic_blocks(ctx, &mir.blocks, function);
/// ctx.builder.position_at_end(ctx.get_block(mir.blocks[0].id)?);
/// functions::allocate_locals(ctx, mir)?;
/// # Ok(())
/// # }
/// ```
pub fn allocate_locals(ctx: &mut CodegenContext<'_>, mir_func: &MirFunction) -> CodegenResult<()> {
    for (idx, local) in mir_func.locals.iter().enumerate() {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Preserve MIR's existing 32-bit local index representation."
        )]
        let local_id = LocalId(idx as u32);

        // Skip if already allocated (parameter)
        if ctx.locals.contains_key(&local_id) {
            continue;
        }

        let local_type = types::translate_type(ctx, &local.ty)?;
        let name = local.name.as_deref().unwrap_or("tmp");
        let alloca = ctx
            .builder
            .build_alloca(local_type, name)
            .map_err(|e| CodegenError::InstructionTranslationError(e.to_string()))?;

        ctx.locals.insert(local_id, alloca);
    }

    Ok(())
}

fn declare_function<'ctx>(
    ctx: &CodegenContext<'ctx>,
    mir_func: &MirFunction,
) -> CodegenResult<FunctionValue<'ctx>> {
    // Translate parameter types
    let param_types: Vec<BasicMetadataTypeEnum<'ctx>> = mir_func
        .params
        .iter()
        .map(|p| types::translate_type(ctx, &p.ty).map(Into::into))
        .collect::<Result<Vec<_>, _>>()?;

    // Translate return type
    let fn_type = if mir_func.return_type == MirType::Void {
        ctx.context.void_type().fn_type(&param_types, false)
    } else {
        let ret_ty = types::translate_type(ctx, &mir_func.return_type)?;

        ret_ty.fn_type(&param_types, false)
    };

    // Add function to module
    let fn_val = ctx.module.add_function(&mir_func.name, fn_type, None);

    Ok(fn_val)
}

/// Keep the language function distinct from the symbol called by the host startup code.
pub(crate) fn generate_entry(
    ctx: &mut CodegenContext<'_>,
    entry: &MirFunction,
) -> CodegenResult<()> {
    native::validate_function(entry)?;

    let function = generate_with_representation(ctx, entry, Representation::Native)?;

    function.as_global_value().set_name("typhon_main");
    function.set_linkage(Linkage::Internal);

    let status_type = ctx.context.i32_type();
    let wrapper = ctx.module.add_function("main", status_type.fn_type(&[], false), None);
    let block = ctx.context.append_basic_block(wrapper, "entry");

    ctx.builder.position_at_end(block);

    let translation_error =
        |error: BuilderError| CodegenError::InstructionTranslationError(error.to_string());
    let call = ctx.builder.build_call(function, &[], "result").map_err(translation_error)?;
    let status = if entry.return_type == MirType::None {
        status_type.const_zero()
    } else {
        let result = call.try_as_basic_value().basic().ok_or_else(|| {
            CodegenError::InvalidFunction("native entry returned no value".to_owned())
        })?;

        // Narrow only at the C ABI boundary. The host observes the low eight status bits.
        ctx.builder
            .build_int_truncate(result.into_int_value(), status_type, "status")
            .map_err(translation_error)?
    };

    ctx.builder.build_return(Some(&status)).map_err(translation_error)?;

    Ok(())
}

/// Generates complete LLVM IR for a MIR function.
///
/// This orchestrates the entire function generation process:
///
/// 1. Translate function signature
/// 2. Create basic blocks
/// 3. Setup parameters with stack allocations
/// 4. Allocate local variables
/// 5. Translate instructions and terminators
/// 6. Verify generated function
///
/// The function generation process follows LLVM's requirements for well-formed IR:
///
/// - Parameters must be allocated on the stack (`alloca`) for mutable access
/// - All basic blocks must have terminators
/// - SSA values must dominate their uses
/// - Function must pass LLVM's verification
///
/// ## Arguments
///
/// - `ctx` - Mutable code generation context
/// - `mir_func` - MIR function to translate
///
/// ## Returns
///
/// The generated LLVM function value.
///
/// ## Errors
///
/// Returns error if any step fails or if LLVM function verification fails.
///
/// ## Example
///
/// ```rust,no_run
/// # use typhon_codegen_llvm::context::CodegenContext;
/// # use typhon_codegen_llvm::error::CodegenResult;
/// # use typhon_mir::function::MirFunction;
/// use typhon_codegen_llvm::functions;
/// # fn example(ctx: &mut CodegenContext<'_>, mir: &MirFunction) -> CodegenResult<()> {
/// let function = functions::generate_function(ctx, mir)?;
/// assert!(function.verify(true));
/// # Ok(())
/// # }
/// ```
pub fn generate_function<'ctx>(
    ctx: &mut CodegenContext<'ctx>,
    mir_func: &MirFunction,
) -> CodegenResult<FunctionValue<'ctx>> {
    generate_with_representation(ctx, mir_func, Representation::for_function(mir_func))
}

pub(crate) fn generate_with_representation<'ctx>(
    ctx: &mut CodegenContext<'ctx>,
    mir_func: &MirFunction,
    representation: Representation,
) -> CodegenResult<FunctionValue<'ctx>> {
    ctx.begin_function(representation);

    // 1. Translate signature and create function
    let llvm_func = declare_function(ctx, mir_func)?;

    ctx.current_function = Some(llvm_func);

    // 2. Create basic blocks FIRST so we can position in them
    blocks::create_basic_blocks(ctx, &mir_func.blocks, llvm_func);

    // 3. Setup parameters with stack allocations at start of first block
    setup_parameters(ctx, mir_func, llvm_func)?;

    // 4. Allocate local variables
    allocate_locals(ctx, mir_func)?;

    // 5. Translate blocks (instructions and terminators)
    blocks::translate_blocks(ctx, &mir_func.blocks)?;

    // 6. Verify function
    if !llvm_func.verify(true) {
        return Err(CodegenError::InvalidFunction(mir_func.name.clone()));
    }

    Ok(llvm_func)
}

/// Sets up function parameters with stack allocations.
///
/// This function allocates stack slots for each parameter at the beginning of the
/// first basic block. Parameters must be stored on the stack to allow mutable access
/// and to maintain a uniform representation for all local variables.
///
/// The process:
///
/// 1. Position builder at start of first MIR basic block
/// 2. For each parameter:
///    - Get the LLVM parameter value
///    - Allocate stack space with the correct type
///    - Store parameter value to stack slot
///    - Track allocation in context for later use
///
/// ## Arguments
///
/// - `ctx` - Mutable code generation context
/// - `mir_func` - MIR function containing parameter information
/// - `llvm_func` - LLVM function to setup parameters for
///
/// ## Returns
///
/// `Ok(())` if parameters were setup successfully.
///
/// ## Errors
///
/// Returns an error if:
///
/// - Parameter not found at expected index
/// - Type translation fails
/// - Stack allocation (`alloca`) fails
/// - Store instruction fails
/// - First basic block not found
///
/// ## Example
///
/// ```rust,no_run
/// # use typhon_codegen_llvm::context::CodegenContext;
/// # use typhon_codegen_llvm::error::CodegenResult;
/// # use typhon_mir::function::MirFunction;
/// use typhon_codegen_llvm::functions;
/// # fn example(ctx: &mut CodegenContext<'_>, mir: &MirFunction) -> CodegenResult<()> {
/// let function = functions::translate_function_signature(ctx, mir)?;
/// typhon_codegen_llvm::blocks::create_basic_blocks(ctx, &mir.blocks, function);
/// ctx.builder.position_at_end(ctx.get_block(mir.blocks[0].id)?);
/// functions::allocate_locals(ctx, mir)?;
/// functions::setup_parameters(ctx, mir, function)?;
/// # Ok(())
/// # }
/// ```
pub fn setup_parameters<'ctx>(
    ctx: &mut CodegenContext<'ctx>,
    mir_func: &MirFunction,
    llvm_func: FunctionValue<'ctx>,
) -> CodegenResult<()> {
    // Position at the end of the first basic block (which should already be created)
    let first_block_id =
        mir_func.blocks.first().ok_or(CodegenError::BlockNotFound(BasicBlockId(0)))?.id;
    let first_bb = ctx.get_block(first_block_id)?;

    // Position at the end of the first block for parameter allocations
    // Since blocks are initially empty, this will add allocas first, then instructions later
    ctx.builder.position_at_end(first_bb);

    // Create stack allocations for each parameter
    for (idx, param) in mir_func.params.iter().enumerate() {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "LLVM parameter lookup uses the existing 32-bit index representation."
        )]
        let llvm_param =
            llvm_func.get_nth_param(idx as u32).ok_or(CodegenError::ParameterNotFound(idx))?;
        let param_type = types::translate_type(ctx, &param.ty)?;
        let alloca = ctx
            .builder
            .build_alloca(param_type, &param.name)
            .map_err(|e| CodegenError::InstructionTranslationError(e.to_string()))?;

        // Store parameter to stack slot
        ctx.builder
            .build_store(alloca, llvm_param)
            .map_err(|e| CodegenError::InstructionTranslationError(e.to_string()))?;

        // Track local allocation
        ctx.locals.insert(param.local, alloca);
    }

    Ok(())
}

/// Translates a MIR function signature to LLVM function declaration.
///
/// Starts a fresh function scope, selects its representation from the supplied MIR and adds
/// the declaration to the module. Complete the body before starting another function.
///
/// ## Arguments
///
/// - `ctx` - Code generation context
/// - `mir_func` - MIR function containing signature information
///
/// ## Returns
///
/// The LLVM function value with the translated signature.
///
/// ## Errors
///
/// Returns an error if:
///
/// - Parameter type translation fails
/// - Return type translation fails
/// - Function creation fails
///
/// ## Type Translation
///
/// - Parameters: Translated using the type translation module
/// - Return type: Void is handled specially, other types are translated normally
/// - Calling convention: LLVM's default; the generated types are not a stable C interface
///
/// ## Example
///
/// ```rust,no_run
/// # use typhon_codegen_llvm::context::CodegenContext;
/// # use typhon_codegen_llvm::error::CodegenResult;
/// # use typhon_mir::function::MirFunction;
/// use typhon_codegen_llvm::functions;
/// # fn example(ctx: &mut CodegenContext<'_>, mir: &MirFunction) -> CodegenResult<()> {
/// let function = functions::translate_function_signature(ctx, mir)?;
/// assert_eq!(function.count_params() as usize, mir.params.len());
/// # Ok(())
/// # }
/// ```
pub fn translate_function_signature<'ctx>(
    ctx: &mut CodegenContext<'ctx>,
    mir_func: &MirFunction,
) -> CodegenResult<FunctionValue<'ctx>> {
    ctx.begin_function(Representation::for_function(mir_func));

    declare_function(ctx, mir_func)
}
