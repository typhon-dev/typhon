//! Code generation context management.
//!
//! This module provides the [`CodegenContext`] struct which manages all state
//! during LLVM IR generation from MIR.

use inkwell::basic_block::BasicBlock;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::types::{BasicTypeEnum, StructType};
use inkwell::values::{BasicValueEnum, FunctionValue, PointerValue};
use rustc_hash::FxHashMap;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, LocalId, ValueId};
use typhon_mir::types::MirType;

use crate::error::{CodegenError, CodegenResult};
use crate::native;

/// Function-wide layout selected before translating the signature.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Representation {
    Native,
    Runtime,
}

impl Representation {
    /// A module can retain runtime operations when a native proof is unavailable.
    pub(crate) fn for_function(function: &MirFunction) -> Self {
        if native::validate_function(function).is_ok() { Self::Native } else { Self::Runtime }
    }
}

/// Central state management for code generation.
///
/// This struct holds all the state needed during code generation including:
/// - LLVM context, module, and builder
/// - Type caches for performance
/// - Value and local variable tracking
/// - Basic block mapping
/// - Runtime function declarations
#[derive(Debug)]
pub struct CodegenContext<'ctx> {
    /// Mapping from MIR `BasicBlockId`s to LLVM basic blocks
    pub blocks: FxHashMap<BasicBlockId, BasicBlock<'ctx>>,
    /// LLVM instruction builder
    pub builder: Builder<'ctx>,
    /// LLVM context reference
    pub context: &'ctx Context,
    /// Currently active function being generated
    pub current_function: Option<FunctionValue<'ctx>>,
    /// Mapping from MIR `LocalId`s to LLVM stack allocations
    pub locals: FxHashMap<LocalId, PointerValue<'ctx>>,
    /// LLVM module being generated
    pub module: Module<'ctx>,
    representation: Representation,
    /// Cache of runtime function declarations
    pub runtime_functions: FxHashMap<String, FunctionValue<'ctx>>,
    /// Cache of named struct types (e.g. `TyphonInt`, `TyphonList`)
    pub struct_types: FxHashMap<String, StructType<'ctx>>,
    /// Cache of translated MIR types to LLVM types
    pub(crate) type_cache: FxHashMap<MirType, BasicTypeEnum<'ctx>>,
    /// Mapping from MIR `ValueId`s to LLVM values (SSA values)
    pub values: FxHashMap<ValueId, BasicValueEnum<'ctx>>,
}

impl<'ctx> CodegenContext<'ctx> {
    /// Create a new code generation context.
    ///
    /// ## Arguments
    ///
    /// - `context` - LLVM context reference
    /// - `module` - LLVM module to generate code into
    /// - `builder` - LLVM instruction builder
    pub fn new(context: &'ctx Context, module: Module<'ctx>, builder: Builder<'ctx>) -> Self {
        Self {
            blocks: FxHashMap::default(),
            builder,
            context,
            current_function: None,
            locals: FxHashMap::default(),
            module,
            representation: Representation::Runtime,
            runtime_functions: FxHashMap::default(),
            struct_types: FxHashMap::default(),
            type_cache: FxHashMap::default(),
            values: FxHashMap::default(),
        }
    }

    /// Select a layout before translating any type, including the function result.
    pub(crate) fn begin_function(&mut self, representation: Representation) {
        self.representation = representation;
        self.type_cache.clear();
        self.blocks.clear();
        self.locals.clear();
        self.values.clear();
        self.current_function = None;
    }

    pub(crate) fn cache_type(&mut self, ty: MirType, llvm_type: BasicTypeEnum<'ctx>) {
        self.type_cache.insert(ty, llvm_type);
    }

    /// Get a basic block by MIR `BasicBlockId`.
    ///
    /// ## Arguments
    ///
    /// - `block_id` - MIR basic block ID
    ///
    /// ## Returns
    ///
    /// The LLVM basic block.
    ///
    /// ## Errors
    ///
    /// Returns [`CodegenError::BlockNotFound`] if the block was not created.
    pub fn get_block(&self, block_id: BasicBlockId) -> CodegenResult<BasicBlock<'ctx>> {
        self.blocks.get(&block_id).copied().ok_or(CodegenError::BlockNotFound(block_id))
    }

    /// Get a local variable allocation by MIR `LocalId`.
    ///
    /// ## Arguments
    ///
    /// - `local` - MIR local variable ID
    ///
    /// ## Returns
    ///
    /// Pointer to the stack allocation for this local.
    ///
    /// ## Errors
    ///
    /// Returns [`CodegenError::LocalNotFound`] if the local was not allocated.
    pub fn get_local(&self, local: LocalId) -> CodegenResult<PointerValue<'ctx>> {
        self.locals.get(&local).copied().ok_or(CodegenError::LocalNotFound(local))
    }

    /// Get a runtime function by name.
    ///
    /// ## Arguments
    ///
    /// - `name` - Runtime function name (e.g. `typhon_add`)
    ///
    /// ## Returns
    ///
    /// The function value if found, or an error if not found.
    ///
    /// ## Errors
    ///
    /// Returns [`CodegenError::RuntimeFunctionNotFound`] if the function was not declared.
    pub fn get_runtime_function(&self, name: &str) -> CodegenResult<FunctionValue<'ctx>> {
        self.runtime_functions
            .get(name)
            .copied()
            .ok_or_else(|| CodegenError::RuntimeFunctionNotFound(name.to_string()))
    }

    /// Get a previously declared struct type by name.
    ///
    /// ## Arguments
    ///
    /// - `name` - Name of the struct type (e.g. `TyphonInt`)
    ///
    /// ## Returns
    ///
    /// The struct type if found, or an error if not found.
    ///
    /// ## Errors
    ///
    /// Returns [`CodegenError::StructTypeNotFound`] if the struct type was not declared.
    pub fn get_struct_type(&self, name: &str) -> CodegenResult<StructType<'ctx>> {
        self.struct_types
            .get(name)
            .copied()
            .ok_or_else(|| CodegenError::StructTypeNotFound(name.to_string()))
    }

    /// Get an SSA value by MIR `ValueId`.
    ///
    /// ## Arguments
    ///
    /// - `value_id` - MIR value ID
    ///
    /// ## Returns
    ///
    /// The LLVM value.
    ///
    /// ## Errors
    ///
    /// Returns [`CodegenError::ValueNotFound`] if the value was not generated.
    pub fn get_value(&self, value_id: ValueId) -> CodegenResult<BasicValueEnum<'ctx>> {
        self.values.get(&value_id).copied().ok_or(CodegenError::ValueNotFound(value_id))
    }

    /// Store a basic block mapped to a MIR `BasicBlockId`.
    ///
    /// ## Arguments
    ///
    /// - `block_id` - MIR basic block ID
    /// - `block` - LLVM basic block to store
    ///
    /// ## Example
    ///
    /// ```rust
    /// # use inkwell::context::Context;
    /// # use typhon_codegen_llvm::context::CodegenContext;
    /// # let llvm = Context::create();
    /// # let mut ctx = CodegenContext::new(&llvm, llvm.create_module("demo"), llvm.create_builder());
    /// # let function = ctx.module.add_function("demo", llvm.void_type().fn_type(&[], false), None);
    /// use typhon_mir::instr::BasicBlockId;
    /// let entry = llvm.append_basic_block(function, "entry");
    /// ctx.set_block(BasicBlockId(0), entry);
    /// assert_eq!(ctx.get_block(BasicBlockId(0))?, entry);
    /// # Ok::<(), typhon_codegen_llvm::error::CodegenError>(())
    /// ```
    pub fn set_block(&mut self, block_id: BasicBlockId, block: BasicBlock<'ctx>) {
        self.blocks.insert(block_id, block);
    }

    /// Store an SSA value mapped to a MIR `ValueId`.
    ///
    /// ## Arguments
    ///
    /// - `value_id` - MIR value ID
    /// - `value` - LLVM value to store
    ///
    /// ## Example
    ///
    /// ```rust
    /// # use inkwell::context::Context;
    /// # use typhon_codegen_llvm::context::CodegenContext;
    /// # let llvm = Context::create();
    /// # let mut ctx = CodegenContext::new(&llvm, llvm.create_module("demo"), llvm.create_builder());
    /// use typhon_mir::instr::ValueId;
    /// let value = llvm.bool_type().const_zero().into();
    /// ctx.set_value(ValueId(0), value);
    /// assert_eq!(ctx.get_value(ValueId(0))?, value);
    /// # Ok::<(), typhon_codegen_llvm::error::CodegenError>(())
    /// ```
    pub fn set_value(&mut self, value_id: ValueId, value: BasicValueEnum<'ctx>) {
        self.values.insert(value_id, value);
    }

    pub(crate) fn uses_native_values(&self) -> bool {
        self.representation == Representation::Native
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{object_layout, types};

    #[test]
    fn cached_types_are_local_to_one_function() {
        let llvm = Context::create();
        let mut ctx =
            CodegenContext::new(&llvm, llvm.create_module("layouts"), llvm.create_builder());

        object_layout::declare_object_types(&mut ctx);
        ctx.begin_function(Representation::Native);

        let native = types::translate_and_cache_type(&mut ctx, &MirType::Int).unwrap();

        assert_eq!(native, llvm.i64_type().into());

        ctx.begin_function(Representation::Runtime);

        let runtime = types::translate_and_cache_type(&mut ctx, &MirType::Int).unwrap();

        assert!(runtime.is_pointer_type());
    }

    #[test]
    fn caching_a_type_cannot_authorize_native_arithmetic() {
        let llvm = Context::create();
        let mut ctx =
            CodegenContext::new(&llvm, llvm.create_module("cache"), llvm.create_builder());

        ctx.cache_type(MirType::Int, llvm.i64_type().into());

        assert!(!ctx.uses_native_values());
    }
}
