//! Operator binding, operand order and comparison boundaries in the expression parser.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use std::ops::Range;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::declarations::AsyncFunctionDecl;
use typhon_ast::expressions::{
    AttributeExpr,
    AwaitExpr,
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    GroupingExpr,
    ListComprehensionExpr,
    UnaryOpExpr,
    UnaryOpKind,
    VariableExpr,
};
use typhon_ast::statements::ReturnStmt;
use typhon_lexer::token::TokenKind;
use typhon_parser::diagnostics::Diagnostic;
use typhon_parser::parser::Parser;

#[rstest::rstest]
fn await_binds_to_primary_before_power(
    #[from(parser_source)]
    #[with("declarations", "await_power")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let id = parser.parse_statement().unwrap();
    let ast = parser.ast();
    let function = ast.get_as::<AsyncFunctionDecl>(id).unwrap();
    let result = ast.get_as::<ReturnStmt>(function.body[0]).unwrap();
    let power = ast.get_as::<BinaryOpExpr>(result.value.unwrap()).unwrap();
    let awaited = ast.get_as::<AwaitExpr>(power.left).unwrap();
    let attribute = ast.get_as::<AttributeExpr>(awaited.value).unwrap();

    assert_eq!(power.op, BinaryOpKind::Pow);
    assert_eq!(ast.resolve(attribute.name), Some("x"));
    assert!(ast.get_as::<CallExpr>(attribute.value).is_ok());
    assert_eq!(ast.get_parent(awaited.value), Some(power.left));
    assert_eq!(&source.text[Range::from(parser.get_node_span(power.left).unwrap())], "await f().x");
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
fn comprehension_filters_share_operator_binding(
    #[with("[a for a in items if not a in b and c if -a ** b]")] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let list = ast.get_as::<ListComprehensionExpr>(root).unwrap();
    let [first, second] = list.generators[0].ifs[..] else { panic!("expected two filters") };
    let conjunction = ast.get_as::<BinaryOpExpr>(first).unwrap();
    let inversion = ast.get_as::<UnaryOpExpr>(conjunction.left).unwrap();
    let negative = ast.get_as::<UnaryOpExpr>(second).unwrap();

    assert_eq!(conjunction.op, BinaryOpKind::And);
    assert_eq!(inversion.op, UnaryOpKind::Not);
    assert_eq!(ast.get_as::<BinaryOpExpr>(inversion.operand).unwrap().op, BinaryOpKind::In);
    assert_eq!(negative.op, UnaryOpKind::Neg);
    assert_eq!(ast.get_as::<BinaryOpExpr>(negative.operand).unwrap().op, BinaryOpKind::Pow);
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
#[case::multiply("-a * b", BinaryOpKind::Mul, UnaryOpKind::Neg, true)]
#[case::signed_exponent("2 ** -n", BinaryOpKind::Pow, UnaryOpKind::Neg, false)]
#[case::logical_and("not a and b", BinaryOpKind::And, UnaryOpKind::Not, true)]
#[case::logical_or("a or not b", BinaryOpKind::Or, UnaryOpKind::Not, false)]
fn keeps_unary_operator_on_one_operand(
    #[case] text: &'static str,
    #[case] binary: BinaryOpKind,
    #[case] unary: UnaryOpKind,
    #[case] left: bool,
    #[with(text)] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().expect(text);
    let expression = parser.ast().get_as::<BinaryOpExpr>(root).unwrap();
    let operand = if left { expression.left } else { expression.right };

    assert_eq!(expression.op, binary);
    assert_eq!(parser.ast().get_as::<UnaryOpExpr>(operand).unwrap().op, unary);
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
fn logical_operands_allow_independent_comparisons(
    #[with("a < b and not not c > d")] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let conjunction = ast.get_as::<BinaryOpExpr>(root).unwrap();
    let outer = ast.get_as::<UnaryOpExpr>(conjunction.right).unwrap();
    let inner = ast.get_as::<UnaryOpExpr>(outer.operand).unwrap();

    assert_eq!(conjunction.op, BinaryOpKind::And);
    assert_eq!(ast.get_as::<BinaryOpExpr>(conjunction.left).unwrap().op, BinaryOpKind::Lt);
    assert_eq!(outer.op, UnaryOpKind::Not);
    assert_eq!(inner.op, UnaryOpKind::Not);
    assert_eq!(ast.get_as::<BinaryOpExpr>(inner.operand).unwrap().op, BinaryOpKind::Gt);
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
fn power_associates_to_the_right(#[with("a ** b ** c")] mut parser: Parser<'static>) {
    let root = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let outer = ast.get_as::<BinaryOpExpr>(root).unwrap();
    let inner = ast.get_as::<BinaryOpExpr>(outer.right).unwrap();

    assert_eq!(outer.op, BinaryOpKind::Pow);
    assert_eq!(inner.op, BinaryOpKind::Pow);
    assert_eq!(ast.get_parent(outer.right), Some(root));
    assert_eq!(Range::from(parser.get_node_span(outer.right).unwrap()), 5..11);
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
#[case::explicit_left("(a < b) <= c", true, BinaryOpKind::LtEq)]
#[case::explicit_right("a < (b <= c)", false, BinaryOpKind::Lt)]
#[case::explicit_not("a + (not b)", false, BinaryOpKind::Add)]
fn preserves_explicit_grouping(
    #[case] text: &'static str,
    #[case] left: bool,
    #[case] operator: BinaryOpKind,
    #[with(text)] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().unwrap();
    let binary = parser.ast().get_as::<BinaryOpExpr>(root).unwrap();
    let grouped = if left { binary.left } else { binary.right };

    assert_eq!(binary.op, operator);

    let group = parser.ast().get_as::<GroupingExpr>(grouped).unwrap();
    let span = Range::from(parser.get_node_span(grouped).unwrap());

    assert_eq!(parser.ast().get_parent(group.expression), Some(grouped));
    assert_eq!(span, text.find('(').unwrap()..text.find(')').unwrap() + 1);
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
#[case::signed("await -x", 6..7)]
#[case::nested("await await x", 6..11)]
fn rejects_await_without_a_primary(
    #[case] text: &'static str,
    #[case] invalid: Range<usize>,
    #[with(text)] mut parser: Parser<'static>,
) {
    let diagnostic = Diagnostic::from(parser.parse_expression().expect_err(text));

    assert_eq!(diagnostic.span.byte_range(), invalid);
    assert!(diagnostic.message.contains("Unexpected token"));
}

#[rstest::rstest]
#[case::middle_call("a < f() <= c", 8..10)]
#[case::membership("a is not b in c", 11..13)]
#[case::negated_membership("a == b not in c", 7..10)]
#[case::identity("a not in b is not c", 11..13)]
#[case::filter("[x for x in xs if a < b < c]", 24..25)]
#[case::subscript("data[a < b < c]", 11..12)]
#[case::slice("data[:a < b < c]", 12..13)]
fn rejects_chained_comparisons_at_second_operator(
    #[case] text: &'static str,
    #[case] second: Range<usize>,
    #[with(text)] mut parser: Parser<'static>,
) {
    let diagnostic = Diagnostic::from(parser.parse_expression().expect_err(text));

    assert_eq!(diagnostic.span.byte_range(), second);
    assert!(diagnostic.message.contains("Chained comparisons"), "{diagnostic:?}");
}

#[rstest::rstest]
#[case::addition("a + not b", 4)]
#[case::comparison("a < not b", 4)]
#[case::sign("-not b", 1)]
#[case::exponent("a ** not b", 5)]
fn rejects_unparenthesized_not_in_tighter_operands(
    #[case] text: &'static str,
    #[case] offset: usize,
    #[with(text)] mut parser: Parser<'static>,
) {
    let diagnostic = Diagnostic::from(parser.parse_expression().expect_err(text));

    assert_eq!(diagnostic.span.byte_range(), offset..offset + 3);
    assert!(diagnostic.message.contains("'not'"));
}

#[rstest::rstest]
#[case::negative("-a ** b", UnaryOpKind::Neg, BinaryOpKind::Pow)]
#[case::positive("+a ** b", UnaryOpKind::Pos, BinaryOpKind::Pow)]
#[case::bitwise("~a ** b", UnaryOpKind::BitNot, BinaryOpKind::Pow)]
#[case::equality("not a == b", UnaryOpKind::Not, BinaryOpKind::Eq)]
#[case::identity("not a is not b", UnaryOpKind::Not, BinaryOpKind::IsNot)]
#[case::membership("not a not in b", UnaryOpKind::Not, BinaryOpKind::NotIn)]
fn unary_wraps_tighter_binary_operator(
    #[case] text: &'static str,
    #[case] unary: UnaryOpKind,
    #[case] binary: BinaryOpKind,
    #[with(text)] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let outer = ast.get_as::<UnaryOpExpr>(root).unwrap();
    let inner = ast.get_as::<BinaryOpExpr>(outer.operand).unwrap();
    let left = ast.get_as::<VariableExpr>(inner.left).unwrap();
    let right = ast.get_as::<VariableExpr>(inner.right).unwrap();

    assert_eq!(outer.op, unary);
    assert_eq!(inner.op, binary);
    assert_eq!(ast.resolve(left.name), Some("a"));
    assert_eq!(ast.resolve(right.name), Some("b"));
    assert_eq!(ast.get_parent(outer.operand), Some(root));
    assert_eq!(ast.get_parent(inner.left), Some(outer.operand));
    assert_eq!(ast.get_parent(inner.right), Some(outer.operand));
    assert_eq!(Range::from(parser.get_node_span(root).unwrap()), 0..text.len());
    assert_eq!(
        Range::from(parser.get_node_span(outer.operand).unwrap()),
        text.find('a').unwrap()..text.len()
    );
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}
