//! Smoke tests for LLVM code generation infrastructure.
//!
//! These tests verify basic functionality of the LLVM codegen crate.

#[path = "fixtures/context.rs"]
pub mod fixtures;

use fixtures::context;
use inkwell::context::Context;
use typhon_codegen_llvm::context::CodegenContext;
use typhon_codegen_llvm::object_layout;

#[rstest::rstest]
fn test_create_context_and_module(#[by_ref] context: &Context) {
    // Test that we can create an LLVM context and module
    let module = context.create_module("test_module");
    let builder = context.create_builder();
    let _ctx = CodegenContext::new(context, module, builder);

    // If we get here without panicking, test passes
}

#[rstest::rstest]
#[case::object_type("TyphonObject")]
#[case::int_type("TyphonInt")]
#[case::float_type("TyphonFloat")]
#[case::bool_type("TyphonBool")]
#[case::str_type("TyphonStr")]
#[case::none_type("TyphonNone")]
#[case::list_type("TyphonList")]
#[case::dict_type("TyphonDict")]
#[case::tuple_type("TyphonTuple")]
#[case::function_type("TyphonFunction")]
#[case::closure_type("TyphonClosure")]
fn test_declare_all_object_types(#[by_ref] context: &Context, #[case] type_name: &str) {
    let module = context.create_module("test_module");
    let builder = context.create_builder();
    let mut ctx = CodegenContext::new(context, module, builder);
    let result = object_layout::declare_object_types(&mut ctx);

    assert!(result.is_ok(), "Failed to declare object types: {result:?}");
    assert!(ctx.get_struct_type(type_name).is_ok(), "Missing struct type: {type_name}");
}

#[rstest::rstest]
fn test_struct_types_have_correct_structure(#[by_ref] context: &Context) {
    // Test that struct types have the expected field counts
    let module = context.create_module("test_module");
    let builder = context.create_builder();
    let mut ctx = CodegenContext::new(context, module, builder);

    object_layout::declare_object_types(&mut ctx).unwrap();

    // TyphonObject has 2 fields (ref_count, type_id)
    let typhon_object = ctx.get_struct_type("TyphonObject").unwrap();

    assert_eq!(typhon_object.count_fields(), 2, "TyphonObject should have 2 fields");

    // TyphonInt has 3 fields (ref_count, type_id, value)
    let typhon_int = ctx.get_struct_type("TyphonInt").unwrap();

    assert_eq!(typhon_int.count_fields(), 3, "TyphonInt should have 3 fields");

    // TyphonStr has 4 fields (ref_count, type_id, data, length)
    let typhon_str = ctx.get_struct_type("TyphonStr").unwrap();

    assert_eq!(typhon_str.count_fields(), 4, "TyphonStr should have 4 fields");

    // TyphonList has 5 fields (ref_count, type_id, items, length, capacity)
    let typhon_list = ctx.get_struct_type("TyphonList").unwrap();

    assert_eq!(typhon_list.count_fields(), 5, "TyphonList should have 5 fields");

    // TyphonClosure has 5 fields (ref_count, type_id, fn_ptr, captures, num_captures)
    let typhon_closure = ctx.get_struct_type("TyphonClosure").unwrap();

    assert_eq!(typhon_closure.count_fields(), 5, "TyphonClosure should have 5 fields");
}
