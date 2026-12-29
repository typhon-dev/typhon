//! Tests for type checking and inference functionality.

use std::collections;

use typhon_analyzer::types::Type;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror, typhon_ast, typhon_source];
#[rstest::rstest]
#[case::dict_same_key_and_value_types_are_compatible(
    Type::Dict(Box::new(Type::Str), Box::new(Type::Int)),
    Type::Dict(Box::new(Type::Str), Box::new(Type::Int))
)]
#[case::function_same_signature_is_compatible(
    Type::Function {
        params: vec![Type::Int, Type::Str],
        return_type: Box::new(Type::Bool),
    },
    Type::Function {
        params: vec![Type::Int, Type::Str],
        return_type: Box::new(Type::Bool),
    }
)]
#[case::list_is_compatible_with_any(Type::List(Box::new(Type::Int)), Type::Any)]
#[case::list_same_element_types_are_compatible(
    Type::List(Box::new(Type::Int)),
    Type::List(Box::new(Type::Int))
)]
#[case::tuple_same_element_types_are_compatible(
    Type::Tuple(vec![Type::Int, Type::Str]),
    Type::Tuple(vec![Type::Int, Type::Str])
)]
fn accepts_compatible_composite_type(#[case] left: Type, #[case] right: Type) {
    assert!(left.is_compatible_with(&right));
}

#[rstest::rstest]
#[case::any_accepts_bool(Type::Any, Type::Bool)]
#[case::bool_accepts_any(Type::Bool, Type::Any)]
#[case::bool_accepts_bool(Type::Bool, Type::Bool)]
#[case::float_accepts_any(Type::Float, Type::Any)]
#[case::float_accepts_float(Type::Float, Type::Float)]
#[case::int_accepts_any(Type::Int, Type::Any)]
#[case::int_accepts_int(Type::Int, Type::Int)]
#[case::none_accepts_none(Type::None, Type::None)]
#[case::str_accepts_any(Type::Str, Type::Any)]
#[case::str_accepts_str(Type::Str, Type::Str)]
fn accepts_compatible_type(#[case] left: Type, #[case] right: Type) {
    assert!(left.is_compatible_with(&right));
}

#[rstest::rstest]
#[case::int_unifies_with_float(Type::Int, Type::Float)]
#[case::int_unifies_with_str(Type::Int, Type::Str)]
fn accepts_incompatible_type_unification(#[case] left: Type, #[case] right: Type) {
    assert!(left.unify(&right).is_some());
}

#[rstest::rstest]
#[case::list_int_unifies_with_list_any(
    Type::List(Box::new(Type::Int)),
    Type::List(Box::new(Type::Any))
)]
#[case::list_int_unifies_with_list_int(
    Type::List(Box::new(Type::Int)),
    Type::List(Box::new(Type::Int))
)]
fn accepts_list_type_unification(#[case] left: Type, #[case] right: Type) {
    assert!(left.unify(&right).is_some());
}

#[rstest::rstest]
#[case::bool_is_subtype_of_any(Type::Bool, Type::Any)]
#[case::float_is_subtype_of_any(Type::Float, Type::Any)]
#[case::float_is_subtype_of_float(Type::Float, Type::Float)]
#[case::int_is_subtype_of_any(Type::Int, Type::Any)]
#[case::int_is_subtype_of_int(Type::Int, Type::Int)]
#[case::none_is_subtype_of_any(Type::None, Type::Any)]
#[case::str_is_subtype_of_any(Type::Str, Type::Any)]
#[case::str_is_subtype_of_str(Type::Str, Type::Str)]
fn accepts_subtype_relationship(#[case] left: Type, #[case] right: Type) {
    assert!(left.is_subtype_of(&right));
}

#[rstest::rstest]
#[case::list_type_substitution_preserves_list_shape(Type::List(Box::new(Type::Any)))]
fn preserves_list_shape_during_substitution(#[case] input: Type) {
    let mut substitutions = collections::HashMap::new();

    drop(substitutions.insert("T".to_string(), Type::Int));

    let result = input.substitute(&substitutions);

    assert!(matches!(result, Type::List(_)));
}

#[rstest::rstest]
#[case::int_ignores_substitution(Type::Int, Type::Int)]
#[case::str_ignores_substitution(Type::Str, Type::Str)]
fn preserves_simple_type_during_substitution(#[case] input: Type, #[case] expected: Type) {
    let mut substitutions = collections::HashMap::new();

    drop(substitutions.insert("T".to_string(), Type::Int));

    assert_eq!(input.substitute(&substitutions), expected);
}

#[rstest::rstest]
#[case::dict_different_value_types_are_incompatible(
    Type::Dict(Box::new(Type::Str), Box::new(Type::Int)),
    Type::Dict(Box::new(Type::Str), Box::new(Type::Bool))
)]
#[case::function_different_signature_is_incompatible(
    Type::Function {
        params: vec![Type::Int, Type::Str],
        return_type: Box::new(Type::Bool),
    },
    Type::Function {
        params: vec![Type::Int],
        return_type: Box::new(Type::Bool),
    }
)]
#[case::list_different_element_types_are_incompatible(
    Type::List(Box::new(Type::Int)),
    Type::List(Box::new(Type::Str))
)]
#[case::tuple_different_element_types_are_incompatible(
    Type::Tuple(vec![Type::Int, Type::Str]),
    Type::Tuple(vec![Type::Int, Type::Bool])
)]
fn rejects_incompatible_composite_type(#[case] left: Type, #[case] right: Type) {
    assert!(!left.is_compatible_with(&right));
}

#[rstest::rstest]
#[case::bool_rejects_int(Type::Bool, Type::Int)]
#[case::float_rejects_int(Type::Float, Type::Int)]
#[case::int_rejects_float(Type::Int, Type::Float)]
#[case::int_rejects_str(Type::Int, Type::Str)]
#[case::str_rejects_int(Type::Str, Type::Int)]
fn rejects_incompatible_type(#[case] left: Type, #[case] right: Type) {
    assert!(!left.is_compatible_with(&right));
}

#[rstest::rstest]
#[case::any_is_not_numeric(Type::Any)]
#[case::bool_is_not_numeric(Type::Bool)]
#[case::none_is_not_numeric(Type::None)]
#[case::str_is_not_numeric(Type::Str)]
fn rejects_non_numeric_type(#[case] input: Type) {
    assert!(!input.is_numeric());
}

#[rstest::rstest]
#[case::float_is_not_subtype_of_int(Type::Float, Type::Int)]
#[case::int_is_not_subtype_of_float(Type::Int, Type::Float)]
#[case::str_is_not_subtype_of_int(Type::Str, Type::Int)]
fn rejects_non_subtype_relationship(#[case] left: Type, #[case] right: Type) {
    assert!(!left.is_subtype_of(&right));
}

#[rstest::rstest]
#[case::numeric_union_is_not_numeric(Type::Union(vec![Type::Int, Type::Float]))]
#[case::partially_numeric_union_is_not_numeric(Type::Union(vec![Type::Int, Type::Str]))]
fn rejects_union_as_numeric(#[case] input: Type) {
    assert!(!input.is_numeric());
}

#[rstest::rstest]
#[case::int_value_attribute_is_not_defined(Type::Int, "value")]
#[case::str_length_attribute_is_not_defined(Type::Str, "length")]
fn rejects_unknown_attribute(#[case] receiver: Type, #[case] attribute_name: &'static str) {
    assert_eq!(receiver.get_attribute(attribute_name), None);
}

#[rstest::rstest]
#[case::int_to_string_method_is_not_defined(Type::Int, "to_string")]
fn rejects_unknown_method(#[case] receiver: Type, #[case] method_name: &'static str) {
    assert_eq!(receiver.get_method(method_name), None);
}

#[rstest::rstest]
#[case::str_upper_method_returns_string(
    Type::Str,
    "upper",
    Type::Function {
        params: vec![],
        return_type: Box::new(Type::Str),
    }
)]
fn resolves_known_method_type(
    #[case] receiver: Type,
    #[case] method_name: &'static str,
    #[case] expected: Type,
) {
    assert_eq!(receiver.get_method(method_name), Some(expected));
}

#[rstest::rstest]
#[case::any_unifies_with_bool(Type::Any, Type::Bool, Type::Bool)]
#[case::bool_unifies_with_bool(Type::Bool, Type::Bool, Type::Bool)]
#[case::float_unifies_with_float(Type::Float, Type::Float, Type::Float)]
#[case::int_unifies_with_any(Type::Int, Type::Any, Type::Int)]
#[case::int_unifies_with_int(Type::Int, Type::Int, Type::Int)]
#[case::str_unifies_with_any(Type::Str, Type::Any, Type::Str)]
#[case::str_unifies_with_str(Type::Str, Type::Str, Type::Str)]
fn resolves_unified_type(#[case] left: Type, #[case] right: Type, #[case] expected: Type) {
    assert_eq!(left.unify(&right), Some(expected));
}

#[rstest::rstest]
#[case::float_is_numeric(Type::Float)]
#[case::int_is_numeric(Type::Int)]
fn validates_numeric_type(#[case] input: Type) {
    assert!(input.is_numeric());
}
