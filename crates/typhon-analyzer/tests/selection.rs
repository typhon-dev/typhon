//! Operand selection and strict return checks for Boolean operators.

#[path = "fixtures/selection.rs"]
pub mod fixtures;

use fixtures::{SelectionFixture, selection};
use typhon_analyzer::error::SemanticError;
use typhon_analyzer::type_checker::literal_truthiness;
use typhon_analyzer::types::Type;
use typhon_ast::expressions::{BinaryOpKind, LiteralValue};
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
fn accepts_reordered_union_annotation(mut selection: SelectionFixture) {
    let flag = selection.variable("flag");
    let right = selection.literal(LiteralValue::Int(42));
    let value = selection.binary(BinaryOpKind::Or, flag, right);
    let int = selection.variable("int");
    let boolean = selection.variable("bool");
    let annotation = selection.binary(BinaryOpKind::BitOr, int, boolean);

    selection.check(value, annotation).expect("all alternatives fit");

    assert_eq!(selection.node_type(annotation), Some(&Type::Union(vec![Type::Int, Type::Bool])));
}

#[rstest::rstest]
fn checks_both_invalid_operands(mut selection: SelectionFixture) {
    let bad = selection.literal(LiteralValue::None);
    let count = selection.literal(LiteralValue::Int(1));
    let left = selection.binary(BinaryOpKind::LShift, bad, count);
    let right = selection.binary(BinaryOpKind::RShift, bad, count);
    let value = selection.binary(BinaryOpKind::And, left, right);
    let annotation = selection.variable("bool");
    let errors = selection.check(value, annotation).expect_err("two invalid shifts");

    assert!(matches!(errors.as_slice(), [
        SemanticError::InvalidOperator { .. },
        SemanticError::InvalidOperator { .. }
    ]));
}

#[rstest::rstest]
fn checks_grouped_conditions(mut selection: SelectionFixture) {
    let flag = selection.variable("flag");
    let right = selection.literal(LiteralValue::Bool(false));
    let first = selection.binary(BinaryOpKind::And, flag, right);
    let second = selection.binary(BinaryOpKind::Or, flag, right);
    let third = selection.group(first);
    let annotation = selection.variable("bool");

    selection.add_conditions(first, second, third);
    selection.check(flag, annotation).expect("valid conditions");

    for id in [first, second, third] {
        assert_eq!(selection.node_type(id), Some(&Type::Bool));
    }
}

#[rstest::rstest]
fn distinguishes_empty_strings_from_unknown_expressions(mut selection: SelectionFixture) {
    let empty = selection.ast.intern("");
    let literal = selection.literal(LiteralValue::String(empty));
    let group = selection.group(literal);
    let flag = selection.variable("flag");

    assert_eq!(literal_truthiness(&selection.ast, group), Some(false));
    assert_eq!(literal_truthiness(&selection.ast, literal), Some(false));
    assert_eq!(literal_truthiness(&selection.ast, flag), None);
}

#[rstest::rstest]
fn exposes_boolean_node_types(mut selection: SelectionFixture) {
    let flag = selection.variable("flag");
    let right = selection.literal(LiteralValue::Bool(false));
    let value = selection.binary(BinaryOpKind::Or, flag, right);
    let annotation = selection.variable("bool");

    selection.check(value, annotation).expect("both alternatives are Boolean");

    for id in [selection.parameter, selection.parameter_type, flag, right, value, annotation] {
        assert_eq!(selection.node_type(id), Some(&Type::Bool));
    }
}

#[rstest::rstest]
fn flattens_unique_alternatives_without_numeric_promotion(
    #[with("int")] mut selection: SelectionFixture,
) {
    let flag = selection.variable("flag");
    let float = selection.literal(LiteralValue::Float(2.0));
    let sum = selection.binary(BinaryOpKind::Add, flag, float);
    let first = selection.binary(BinaryOpKind::Or, flag, sum);
    let second = selection.binary(BinaryOpKind::Or, first, flag);
    let none = selection.literal(LiteralValue::None);
    let value = selection.binary(BinaryOpKind::Or, second, none);
    let annotation = selection.variable("Any");

    selection.check(value, annotation).expect("Any accepts all alternatives");

    assert_eq!(
        selection.node_type(value),
        Some(&Type::Union(vec![Type::Int, Type::Float, Type::None]))
    );
}

#[rstest::rstest]
fn infers_guarded_call(#[with("int")] mut selection: SelectionFixture) {
    let flag = selection.variable("flag");
    let call = selection.probe_call();
    let value = selection.binary(BinaryOpKind::And, flag, call);
    let annotation = selection.variable("int");

    selection.check(value, annotation).expect("both operands are integers");

    assert_eq!(selection.node_type(call), Some(&Type::Int));
}

#[rstest::rstest]
fn infers_nested_group(#[with("int")] mut selection: SelectionFixture) {
    let flag = selection.variable("flag");
    let right = selection.literal(LiteralValue::Int(42));
    let inner = selection.binary(BinaryOpKind::And, flag, right);
    let group = selection.group(inner);
    let value = selection.binary(BinaryOpKind::Or, flag, group);
    let annotation = selection.variable("int");

    selection.check(value, annotation).expect("all operands are integers");

    assert_eq!(selection.node_type(group), Some(&Type::Int));
}

#[rstest::rstest]
#[case::false_and_keeps_false(LiteralValue::Bool(false), BinaryOpKind::And, Type::Bool)]
#[case::true_and_selects_integer(LiteralValue::Bool(true), BinaryOpKind::And, Type::Int)]
#[case::zero_or_selects_integer(LiteralValue::Float(0.0), BinaryOpKind::Or, Type::Int)]
#[case::nonzero_or_keeps_float(LiteralValue::Float(2.0), BinaryOpKind::Or, Type::Float)]
#[case::none_and_keeps_none(LiteralValue::None, BinaryOpKind::And, Type::None)]
#[case::none_or_selects_integer(LiteralValue::None, BinaryOpKind::Or, Type::Int)]
fn infers_selected_literal(
    #[case] left: LiteralValue,
    #[case] op: BinaryOpKind,
    #[case] expected: Type,
    mut selection: SelectionFixture,
) {
    let left = selection.literal(left);
    let right = selection.literal(LiteralValue::Int(42));
    let value = selection.binary(op, left, right);
    let annotation = selection.variable("Any");

    selection.check(value, annotation).expect("valid selection");

    assert_eq!(selection.node_type(value), Some(&expected));
    assert_eq!(selection.node_type(right), Some(&Type::Int));
}

#[rstest::rstest]
#[case::and_skips_false(false, BinaryOpKind::And)]
#[case::or_skips_true(true, BinaryOpKind::Or)]
fn rejects_invalid_skipped_operand(
    #[case] condition: bool,
    #[case] op: BinaryOpKind,
    mut selection: SelectionFixture,
) {
    let left = selection.literal(LiteralValue::Bool(condition));
    let bad = selection.literal(LiteralValue::None);
    let count = selection.literal(LiteralValue::Int(1));
    let invalid = selection.binary(BinaryOpKind::LShift, bad, count);
    let grouped = selection.group(invalid);
    let value = selection.binary(op, left, grouped);
    let annotation = selection.variable("bool");
    let errors = selection.check(value, annotation).expect_err("invalid shift");

    assert!(matches!(errors.as_slice(), [SemanticError::InvalidOperator { .. }]));
}

#[rstest::rstest]
#[case::bool_cannot_accept_integer("bool")]
#[case::int_cannot_accept_boolean("int")]
fn rejects_partial_union_return(#[case] name: &str, mut selection: SelectionFixture) {
    let flag = selection.variable("flag");
    let right = selection.literal(LiteralValue::Int(42));
    let value = selection.binary(BinaryOpKind::And, flag, right);
    let annotation = selection.variable(name);
    let errors = selection.check(value, annotation).expect_err("both alternatives must fit");
    let [SemanticError::ReturnTypeMismatch { found, .. }] = errors.as_slice() else {
        panic!("expected a return mismatch, got {errors:?}");
    };

    assert_eq!(**found, Type::Union(vec![Type::Bool, Type::Int]));
}

#[rstest::rstest]
fn rejects_selected_integer_for_boolean_return(mut selection: SelectionFixture) {
    let left = selection.literal(LiteralValue::Int(1));
    let right = selection.literal(LiteralValue::Int(2));
    let value = selection.binary(BinaryOpKind::And, left, right);
    let annotation = selection.variable("bool");
    let errors = selection.check(value, annotation).expect_err("integers are not booleans");
    let [SemanticError::ReturnTypeMismatch { expected, found, .. }] = errors.as_slice() else {
        panic!("expected a return mismatch, got {errors:?}");
    };

    assert_eq!(**expected, Type::Bool);
    assert_eq!(**found, Type::Int);
}

#[rstest::rstest]
fn rejects_value_for_explicit_none(mut selection: SelectionFixture) {
    let left = selection.literal(LiteralValue::Int(0));
    let right = selection.literal(LiteralValue::Bool(true));
    let value = selection.binary(BinaryOpKind::And, left, right);
    let annotation = selection.literal(LiteralValue::None);
    let errors = selection.check(value, annotation).expect_err("zero is not None");
    let [SemanticError::ReturnTypeMismatch { expected, found, .. }] = errors.as_slice() else {
        panic!("expected a return mismatch, got {errors:?}");
    };

    assert_eq!(**expected, Type::None);
    assert_eq!(**found, Type::Int);
}
