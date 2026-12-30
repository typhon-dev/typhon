//! Direct AST regressions for function argument modes and the variadic boundary.

#[path = "fixtures/arguments.rs"]
pub mod fixtures;

use fixtures::{
    ArgumentCallFixture,
    ArgumentExpansion,
    FirstParameter,
    TrailingParameter,
    argument_call,
};
use typhon_analyzer::error::SemanticError;
use typhon_macros::unused_deps;
use typhon_source::types::Span;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
#[case::empty_tuple_after_fixed(1, ArgumentExpansion::Tuple(1))]
#[case::empty_dictionary_after_fixed(1, ArgumentExpansion::Dict(1))]
#[case::tuple_before_fixed(1, ArgumentExpansion::Tuple(0))]
#[case::dictionary_before_fixed(1, ArgumentExpansion::Dict(0))]
fn accepts_expansion_without_assuming_one_positional_value(
    #[case] positional_count: usize,
    #[case] expansion: ArgumentExpansion,
    #[with(
        TrailingParameter::Absent,
        FirstParameter::PositionalOrKeyword,
        positional_count,
        &[],
        Some(expansion)
    )]
    argument_call: ArgumentCallFixture,
) {
    let _ = (positional_count, expansion);
    let result = argument_call.check();

    assert!(result.is_ok(), "expansions are not single positional values: {result:?}");
}

#[rstest::rstest]
fn accepts_positional_only_name_as_independent_variadic_keyword(
    #[with(TrailingParameter::VariadicKeyword, FirstParameter::PositionalOnly, 1, &["first"])]
    argument_call: ArgumentCallFixture,
) {
    let result = argument_call.check();

    assert!(result.is_ok(), "the keyword should be captured by **options: {result:?}");
}

#[rstest::rstest]
#[case::zero_extra_uses_keyword_default(1, &[])]
#[case::one_extra_uses_keyword_default(2, &[])]
#[case::two_extra_uses_keyword_default(3, &[])]
#[case::four_extra_uses_keyword_default(5, &[])]
#[case::zero_extra_with_explicit_keyword(1, &["flag"])]
#[case::two_extra_with_explicit_keyword(3, &["flag"])]
fn accepts_varargs_before_defaulted_keyword_only(
    #[case] positional_count: usize,
    #[case] keyword_names: &[&str],
    #[with(
        TrailingParameter::Variadic,
        FirstParameter::PositionalOrKeyword,
        positional_count,
        keyword_names
    )]
    argument_call: ArgumentCallFixture,
) {
    let _ = (positional_count, keyword_names);
    let result = argument_call.check();

    assert!(result.is_ok(), "varargs should absorb extra positional arguments: {result:?}");
}

#[rstest::rstest]
#[case::tuple_after_invalid_prefix(ArgumentExpansion::Tuple(2))]
#[case::dictionary_after_invalid_prefix(ArgumentExpansion::Dict(2))]
fn rejects_known_keyword_only_violation_before_expansion(
    #[case] expansion: ArgumentExpansion,
    #[with(TrailingParameter::Absent, FirstParameter::PositionalOrKeyword, 2, &[], Some(expansion))]
    argument_call: ArgumentCallFixture,
) {
    let _ = expansion;
    let errors = argument_call
        .check()
        .expect_err("an expansion must not bypass a preceding fixed-argument violation");

    assert!(matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
        if message.contains("keyword-only") && *span == Span::new(102, 103)));
}

#[rstest::rstest]
#[case::bare_star(TrailingParameter::Absent, 2, Span::new(102, 103))]
#[case::ordinary_args_before_bare_star(TrailingParameter::Ordinary, 3, Span::new(104, 105))]
fn rejects_positional_argument_for_keyword_only(
    #[case] trailing: TrailingParameter,
    #[case] positional_count: usize,
    #[case] expected_span: Span,
    #[with(trailing, FirstParameter::PositionalOrKeyword, positional_count)]
    argument_call: ArgumentCallFixture,
) {
    let _ = (trailing, positional_count);
    let errors =
        argument_call.check().expect_err("a bare star should not absorb positional arguments");

    assert!(
        matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
            if message.contains("'flag'") && message.contains("keyword-only")
                && *span == expected_span),
        "expected a keyword-only error at the offending positional argument: {errors:?}"
    );
}

#[rstest::rstest]
#[case::tuple_before_keyword(ArgumentExpansion::Tuple(1))]
#[case::dictionary_before_keyword(ArgumentExpansion::Dict(1))]
fn rejects_positional_only_keyword_even_with_expansion(
    #[case] expansion: ArgumentExpansion,
    #[with(
        TrailingParameter::Absent,
        FirstParameter::PositionalOnly,
        1,
        &["first"],
        Some(expansion)
    )]
    argument_call: ArgumentCallFixture,
) {
    let _ = expansion;
    let errors = argument_call
        .check()
        .expect_err("deferred positional cardinality must not bypass keyword-mode checks");

    assert!(matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
        if message.contains("positional-only") && *span == Span::new(200, 210)));
}

#[rstest::rstest]
#[case::no_positional_arguments(0)]
#[case::zero_extra_positional_arguments(1)]
#[case::one_extra_positional_argument(2)]
#[case::two_extra_positional_arguments(3)]
#[case::four_extra_positional_arguments(5)]
fn rejects_positional_only_keyword_even_with_varargs(
    #[case] positional_count: usize,
    #[with(
        TrailingParameter::Variadic,
        FirstParameter::PositionalOnly,
        positional_count,
        &["first"]
    )]
    argument_call: ArgumentCallFixture,
) {
    let _ = positional_count;
    let errors =
        argument_call.check().expect_err("varargs must not bypass positional-only keyword checks");

    assert!(
        matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
            if message.contains("'first'") && message.contains("positional-only")
                && *span == Span::new(200, 210)),
        "expected a positional-only error at the keyword argument: {errors:?}"
    );
}

#[rstest::rstest]
fn rejects_positional_only_keyword_without_variadic_keyword_capture(
    #[with(TrailingParameter::KeywordOnly, FirstParameter::PositionalOnly, 1, &["first"])]
    argument_call: ArgumentCallFixture,
) {
    let errors = argument_call
        .check()
        .expect_err("an ordinary keyword-only parameter is not a keyword capture");

    assert!(matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
        if message.contains("positional-only") && *span == Span::new(200, 210)));
}
