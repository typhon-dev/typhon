//! Each test owns its LLVM context so modules and builders can borrow it without leaking it.

use inkwell::context::Context;
use typhon_codegen_llvm::context::CodegenContext;
use typhon_codegen_llvm::{object_layout, runtime};

/// Build the code generation state required by a translation test.
pub trait TestContext {
    /// Declare object types and runtime functions for complete MIR functions.
    fn for_functions(&self) -> CodegenContext<'_>;

    /// Position the builder in an empty function for individual instructions.
    fn for_instructions(&self) -> CodegenContext<'_>;

    /// Declare the runtime functions used by instructions and terminators.
    fn with_runtime(&self) -> CodegenContext<'_>;

    /// Declare the object layouts used by type translation.
    fn with_types(&self) -> CodegenContext<'_>;
}

impl TestContext for Context {
    fn for_functions(&self) -> CodegenContext<'_> {
        let mut ctx = self.with_types();

        runtime::declare_runtime_functions(&mut ctx).expect("Failed to declare runtime functions");

        ctx
    }

    fn for_instructions(&self) -> CodegenContext<'_> {
        let ctx = self.with_runtime();
        let fn_type = self.void_type().fn_type(&[], false);
        let function = ctx.module.add_function("test_fn", fn_type, None);
        let entry = self.append_basic_block(function, "entry");

        ctx.builder.position_at_end(entry);

        ctx
    }

    fn with_runtime(&self) -> CodegenContext<'_> {
        let mut ctx = CodegenContext::new(self, self.create_module("test"), self.create_builder());

        runtime::declare_runtime_functions(&mut ctx).expect("Failed to declare runtime functions");

        ctx
    }

    fn with_types(&self) -> CodegenContext<'_> {
        let mut ctx = CodegenContext::new(self, self.create_module("test"), self.create_builder());

        object_layout::declare_object_types(&mut ctx).expect("Failed to declare object types");

        ctx
    }
}

/// Provide a fresh LLVM context for one test or named case.
#[rstest::fixture]
pub fn context() -> Context {
    Context::create()
}
