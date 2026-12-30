//! Type translation tests for LLVM code generation.
//!
//! These tests verify that MIR types are correctly translated to their LLVM type
//! representations.

#[path = "fixtures/context.rs"]
pub mod fixtures;

use fixtures::{TestContext, context};
use inkwell::context::Context;
use typhon_codegen_llvm::types;
use typhon_mir::types::MirType;

#[rstest::rstest]
fn test_complex_dict_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let complex_dict_type = types::translate_type(&ctx, &MirType::Dict {
        key: Box::new(MirType::Tuple(vec![MirType::Int, MirType::Str])),
        value: Box::new(MirType::List(Box::new(MirType::Float))),
    })
    .expect("Failed to translate complex Dict type");

    assert!(complex_dict_type.is_pointer_type(), "Complex Dict should translate to pointer type");
}

#[rstest::rstest]
fn test_complex_list_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let complex_list_type = types::translate_type(
        &ctx,
        &MirType::List(Box::new(MirType::Tuple(vec![MirType::Int, MirType::Str]))),
    )
    .expect("Failed to translate complex List type");

    assert!(complex_list_type.is_pointer_type(), "Complex List should translate to pointer type");
}

#[rstest::rstest]
fn test_nested_ref_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let nested_ref_type =
        types::translate_type(&ctx, &MirType::Ref(Box::new(MirType::Ref(Box::new(MirType::Int)))))
            .expect("Failed to translate nested Ref type");

    assert!(nested_ref_type.is_pointer_type(), "Nested Ref should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_bool_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let bool_type =
        types::translate_type(&ctx, &MirType::Bool).expect("Failed to translate Bool type");

    assert!(bool_type.is_int_type(), "Bool should translate to int type");

    let int_type = bool_type.into_int_type();

    assert_eq!(int_type.get_bit_width(), 1, "Bool should be i1 (1-bit integer)");
}

#[rstest::rstest]
fn test_translate_closure_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let closure_type = types::translate_type(&ctx, &MirType::Closure {
        params: vec![MirType::Int],
        return_type: Box::new(MirType::Int),
        captured: vec![MirType::Str],
    })
    .expect("Failed to translate Closure type");

    assert!(closure_type.is_pointer_type(), "Closure should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_dict_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let dict_type = types::translate_type(&ctx, &MirType::Dict {
        key: Box::new(MirType::Str),
        value: Box::new(MirType::Int),
    })
    .expect("Failed to translate Dict type");

    assert!(dict_type.is_pointer_type(), "Dict should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_float_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let float_type =
        types::translate_type(&ctx, &MirType::Float).expect("Failed to translate Float type");

    assert!(float_type.is_pointer_type(), "Float should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_function_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let function_type = types::translate_type(&ctx, &MirType::Function {
        params: vec![MirType::Int, MirType::Int],
        return_type: Box::new(MirType::Int),
    })
    .expect("Failed to translate Function type");

    assert!(function_type.is_pointer_type(), "Function should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_int_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let int_type =
        types::translate_type(&ctx, &MirType::Int).expect("Failed to translate Int type");

    assert!(int_type.is_pointer_type(), "Int should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_list_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let list_type = types::translate_type(&ctx, &MirType::List(Box::new(MirType::Int)))
        .expect("Failed to translate List type");

    assert!(list_type.is_pointer_type(), "List should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_none_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let none_type =
        types::translate_type(&ctx, &MirType::None).expect("Failed to translate None type");

    assert!(none_type.is_pointer_type(), "None should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_object_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let object_type = types::translate_type(&ctx, &MirType::Object { type_id: Some(42) })
        .expect("Failed to translate Object type");

    assert!(object_type.is_pointer_type(), "Object should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_ref_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let ref_type = types::translate_type(&ctx, &MirType::Ref(Box::new(MirType::Int)))
        .expect("Failed to translate Ref type");

    assert!(ref_type.is_pointer_type(), "Ref should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_str_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let str_type =
        types::translate_type(&ctx, &MirType::Str).expect("Failed to translate Str type");

    assert!(str_type.is_pointer_type(), "Str should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_tuple_type(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let tuple_type = types::translate_type(&ctx, &MirType::Tuple(vec![MirType::Int, MirType::Str]))
        .expect("Failed to translate Tuple type");

    assert!(tuple_type.is_pointer_type(), "Tuple should translate to pointer type");
}

#[rstest::rstest]
fn test_translate_void_type_error(#[by_ref] context: &Context) {
    let ctx = context.with_types();
    let result = types::translate_type(&ctx, &MirType::Void);

    assert!(result.is_err(), "Void type should produce an error");

    match result {
        Err(e) => {
            let error_msg = e.to_string();

            assert!(
                error_msg.contains("Void"),
                "Error message should mention Void, got: {error_msg}"
            );
        }
        Ok(_) => panic!("Expected error for Void type"),
    }
}

#[rstest::rstest]
fn test_type_caching(#[by_ref] context: &Context) {
    let mut ctx = context.with_types();
    let mir_type = MirType::Int;
    let first_translation =
        types::translate_and_cache_type(&mut ctx, &mir_type).expect("First translation failed");
    let second_translation =
        types::translate_type(&ctx, &mir_type).expect("Second translation failed");

    assert_eq!(
        first_translation, second_translation,
        "Cached type should be identical to original"
    );

    // Verify caching by translating again - should hit cache
    let third_translation =
        types::translate_type(&ctx, &mir_type).expect("Third translation failed");

    assert_eq!(first_translation, third_translation, "Third translation should also match");
}
