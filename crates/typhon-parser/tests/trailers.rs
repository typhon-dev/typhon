//! Calls and subscripts on primary expressions.

#[path = "fixtures/parsers.rs"]
pub mod fixtures;

use std::ops::Range;

use fixtures::parser;
use typhon_ast::expressions::{
    ArgumentExpr,
    AttributeExpr,
    BinaryOpExpr,
    CallExpr,
    GeneratorExpr,
    SliceExpr,
    StarredExpr,
    SubscriptionExpr,
    TupleExpr,
    VariableExpr,
};
use typhon_lexer::token::TokenKind;
use typhon_parser::diagnostics::Diagnostic;
use typhon_parser::parser::Parser;

#[rstest::rstest]
fn chained_trailers_end_at_their_own_delimiter(
    #[with("a[i].m(x)[j] + b")] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let binary = ast.get_as::<BinaryOpExpr>(root).unwrap();
    let outer = ast.get_as::<SubscriptionExpr>(binary.left).unwrap();
    let call = ast.get_as::<CallExpr>(outer.value).unwrap();
    let method = ast.get_as::<AttributeExpr>(call.func).unwrap();

    assert!(ast.get_as::<SubscriptionExpr>(method.value).is_ok());
    assert_eq!(Range::from(parser.get_node_span(method.value).unwrap()), 0..4);
    assert_eq!(Range::from(parser.get_node_span(outer.value).unwrap()), 0..9);
    assert_eq!(Range::from(parser.get_node_span(binary.left).unwrap()), 0..12);
    assert_eq!(ast.get_parent(call.func), Some(outer.value));
    assert_eq!(ast.get_parent(outer.index), Some(binary.left));
    assert!(parser.check(TokenKind::EndOfFile));
}

#[rstest::rstest]
#[case::sequence_then_mapping("f(*a, b=1, **kw)", 2..4, 6..9, 11..15)]
#[case::sequence_after_keyword("f(b=1, *a, **kw)", 7..9, 2..5, 11..15)]
fn distinguishes_sequence_and_mapping_arguments(
    #[case] text: &'static str,
    #[case] sequence: Range<usize>,
    #[case] named: Range<usize>,
    #[case] mapping: Range<usize>,
    #[with(text)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().expect(text);
    let ast = parser.ast();
    let call = ast.get_as::<CallExpr>(id).unwrap();
    let [positional] = call.args[..] else { panic!("expected one positional spread") };
    let [keyword, expanded] = call.keywords[..] else { panic!("expected two keyword arguments") };
    let args = ast.get_as::<StarredExpr>(positional).unwrap();
    let argument = ast.get_as::<ArgumentExpr>(keyword).unwrap();
    let kwargs = ast.get_as::<StarredExpr>(expanded).unwrap();

    assert_eq!(ast.resolve(argument.name), Some("b"));
    assert_eq!(Range::from(parser.get_node_span(positional).unwrap()), sequence);
    assert_eq!(Range::from(parser.get_node_span(keyword).unwrap()), named);
    assert_eq!(Range::from(parser.get_node_span(expanded).unwrap()), mapping);
    assert_eq!(ast.get_parent(args.value), Some(positional));
    assert_eq!(ast.get_parent(argument.value), Some(keyword));
    assert_eq!(ast.get_parent(kwargs.value), Some(expanded));
    assert_eq!(ast.get_parent(expanded), Some(id));
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
#[case::sole_generator("sum(v for v in xs)", 1, 3..18)]
#[case::grouped_generator("f((v for v in xs), 1)", 2, 2..17)]
#[case::starred_generator("f(*v for v in xs)", 1, 1..17)]
fn generator_arguments_keep_their_parentheses(
    #[case] text: &'static str,
    #[case] count: usize,
    #[case] span: Range<usize>,
    #[with(text)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().expect(text);
    let call = parser.ast().get_as::<CallExpr>(id).unwrap();
    let generator = parser.ast().get_as::<GeneratorExpr>(call.args[0]).unwrap();

    assert_eq!(call.args.len(), count);
    assert_eq!(generator.generators.len(), 1);
    assert_eq!(Range::from(parser.get_node_span(call.args[0]).unwrap()), span);
    assert_eq!(parser.ast().get_parent(call.args[0]), Some(id));
    assert!(parser.check(TokenKind::EndOfFile));
}

#[rstest::rstest]
fn mixed_dimensions_keep_bounds_and_parents(
    #[with("a[:, j, *idx, 1:3:2, ::-1]")] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let access = ast.get_as::<SubscriptionExpr>(root).unwrap();
    let tuple = ast.get_as::<TupleExpr>(access.index).unwrap();
    let [all, index, spread, bounded, reverse] = tuple.elements[..] else {
        panic!("expected five dimensions")
    };
    let slice = ast.get_as::<SliceExpr>(bounded).unwrap();
    let step = ast.get_as::<SliceExpr>(reverse).unwrap().step.unwrap();

    assert_eq!(Range::from(parser.get_node_span(all).unwrap()), 2..3);
    assert!(ast.get_as::<VariableExpr>(index).is_ok());
    assert!(ast.get_as::<StarredExpr>(spread).is_ok());
    assert_eq!(Range::from(parser.get_node_span(bounded).unwrap()), 14..19);
    assert_eq!(ast.get_parent(slice.start.unwrap()), Some(bounded));
    assert_eq!(ast.get_parent(slice.stop.unwrap()), Some(bounded));
    assert_eq!(ast.get_parent(slice.step.unwrap()), Some(bounded));
    assert_eq!(ast.get_parent(step), Some(reverse));
    assert!(tuple.elements.iter().all(|&id| ast.get_parent(id) == Some(access.index)));
    assert!(parser.check(TokenKind::EndOfFile));
}

#[rstest::rstest]
#[case::interleaved("f(x=1, *xs, **d, y=2)", 1, 3)]
#[case::multiple_mappings("f(**a, k=1, **b,)", 0, 3)]
#[case::multiple_sequences("f(*a, b, *c,)", 3, 0)]
#[case::power("f(x ** y)", 1, 0)]
#[case::empty("f()", 0, 0)]
fn preserves_argument_groups(
    #[case] text: &'static str,
    #[case] positional: usize,
    #[case] keywords: usize,
    #[with(text)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().expect(text);
    let call = parser.ast().get_as::<CallExpr>(id).unwrap();

    assert_eq!(call.args.len(), positional);
    assert_eq!(call.keywords.len(), keywords);
    assert!(parser.check(TokenKind::EndOfFile));
}

#[rstest::rstest]
#[case::after_keyword("f(a=1, 2)", 7..8)]
#[case::after_mapping("f(**kw, x)", 8..9)]
#[case::sequence_after_mapping("f(**d, *xs)", 7..8)]
#[case::keyword_spread_value("f(k=*xs)", 4..5)]
#[case::nested_spread("f(** *xs)", 5..6)]
#[case::keyword_then_sequence_then_positional("f(k=1, *xs, y)", 12..13)]
#[case::generator_with_sibling("f(v for v in xs, 1)", 15..16)]
#[case::generator_after_sibling("f(1, v for v in xs)", 7..10)]
#[case::bare_mapping("**kw", 0..2)]
#[case::mapping_index("a[**kw]", 2..4)]
#[case::starred_lower("a[*idx:2]", 6..7)]
#[case::starred_upper("a[1:*idx]", 4..5)]
#[case::starred_step("a[::*idx]", 4..5)]
#[case::empty_index("a[]", 2..3)]
#[case::extra_colon("a[:::]", 4..5)]
fn rejects_invalid_trailers_at_the_offending_token(
    #[case] text: &'static str,
    #[case] span: Range<usize>,
    #[with(text)] mut parser: Parser<'static>,
) {
    let diagnostic = Diagnostic::from(parser.parse_expression().expect_err(text));

    assert_eq!(diagnostic.span.byte_range(), span, "{diagnostic:?}");
}

#[rstest::rstest]
#[case::full("a[:]", 2..3, [false, false, false])]
#[case::omitted_step("a[::]", 2..4, [false, false, false])]
#[case::lower_only("a[1:]", 2..4, [true, false, false])]
#[case::upper_only("a[:n]", 2..4, [false, true, false])]
#[case::all_bounds("a[1:3:2]", 2..7, [true, true, true])]
fn single_slice_keeps_optional_bounds(
    #[case] text: &'static str,
    #[case] span: Range<usize>,
    #[case] bounds: [bool; 3],
    #[with(text)] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().expect(text);
    let subscript = parser.ast().get_as::<SubscriptionExpr>(root).unwrap();
    let slice = parser.ast().get_as::<SliceExpr>(subscript.index).unwrap();

    assert_eq!(Range::from(parser.get_node_span(subscript.index).unwrap()), span);
    assert_eq!([slice.start.is_some(), slice.stop.is_some(), slice.step.is_some()], bounds);
    assert!(parser.check(TokenKind::EndOfFile));
}

#[rstest::rstest]
#[case::starred("a[*idx]", 2..6, true)]
#[case::trailing_comma("a[i,]", 2..4, false)]
fn tuple_index_with_one_item(
    #[case] text: &'static str,
    #[case] span: Range<usize>,
    #[case] starred: bool,
    #[with(text)] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().expect(text);
    let ast = parser.ast();
    let subscript = ast.get_as::<SubscriptionExpr>(root).unwrap();
    let tuple = ast.get_as::<TupleExpr>(subscript.index).unwrap();

    assert_eq!(tuple.elements.len(), 1);
    assert_eq!(ast.get_as::<StarredExpr>(tuple.elements[0]).is_ok(), starred);
    assert_eq!(ast.get_parent(tuple.elements[0]), Some(subscript.index));
    assert_eq!(Range::from(parser.get_node_span(subscript.index).unwrap()), span);
    assert!(parser.check(TokenKind::EndOfFile));
}
