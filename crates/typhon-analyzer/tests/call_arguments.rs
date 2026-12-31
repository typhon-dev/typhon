//! Type checking for argument expressions even when the call is short-circuited.

#[path = "fixtures/call_arguments.rs"]
pub mod fixtures;

use fixtures::{ArgumentForm, ArgumentValue, GuardedCallFixture, guarded_call};
use typhon_analyzer::error::SemanticError;
use typhon_analyzer::types::Type;
use typhon_macros::unused_deps;
use typhon_source::types::Span;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
#[case::matching_positional(ArgumentForm::Positional, ArgumentValue::Integer)]
#[case::matching_keyword(ArgumentForm::Keyword, ArgumentValue::Integer)]
#[case::expansion_not_bound_as_one_string(ArgumentForm::Expanded, ArgumentValue::String)]
#[case::mapping_not_bound_as_named_value(ArgumentForm::Mapping, ArgumentValue::Integer)]
fn accepts_compatible_or_unbound_argument(
    #[case] form: ArgumentForm,
    #[case] value: ArgumentValue,
    #[with(form, value)] guarded_call: GuardedCallFixture,
) {
    let _ = (form, value);

    guarded_call.check().expect("no definite type mismatch");
}

#[rstest::rstest]
#[case::positional_shift(ArgumentForm::Positional)]
#[case::keyword_shift(ArgumentForm::Keyword)]
#[case::expanded_shift(ArgumentForm::Expanded)]
#[case::mapping_shift(ArgumentForm::Mapping)]
fn propagates_invalid_argument_expression(
    #[case] form: ArgumentForm,
    #[with(form, ArgumentValue::InvalidShift)] guarded_call: GuardedCallFixture,
) {
    let _ = form;
    let errors = guarded_call.check().expect_err("invalid shift in skipped call");

    assert!(matches!(errors.as_slice(), [SemanticError::InvalidOperator { span, .. }]
        if *span == Span::new(40, 49)));
}

#[rstest::rstest]
#[case::positional_string(ArgumentForm::Positional)]
#[case::keyword_string(ArgumentForm::Keyword)]
fn rejects_primitive_argument_mismatch(
    #[case] form: ArgumentForm,
    #[with(form, ArgumentValue::String)] guarded_call: GuardedCallFixture,
) {
    let _ = form;
    let errors = guarded_call.check().expect_err("string passed to int parameter");
    let [SemanticError::TypeMismatch { expected, found, span }] = errors.as_slice() else {
        panic!("expected an argument type mismatch, got {errors:?}");
    };

    assert_eq!(**expected, Type::Int);
    assert_eq!(**found, Type::Str);
    assert_eq!(*span, Span::new(40, 49));
}
