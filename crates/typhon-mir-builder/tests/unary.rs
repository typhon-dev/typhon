//! Unary expression lowering from constructed AST nodes to MIR.

#[path = "fixtures/unary.rs"]
pub mod fixtures;

use fixtures::{UnaryAstFixture, unary_ast};
use typhon_ast::expressions::{CallExpr, ListExpr, UnaryOpKind};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_mir::instr::{MirInstr, UnOpKind, ValueId};
use typhon_mir_builder::error::LoweringError;
use typhon_source::types::Span;

#[rstest::rstest]
fn unary_plus_evaluates_call_once(mut unary_ast: UnaryAstFixture) {
    let call = AnyNode::CallExpr(CallExpr::new(unary_ast.x, vec![], vec![]));
    let operand = unary_ast.ast.alloc_node(NodeKind::Expression, call, Span::default());
    let (result, instrs) = unary_ast.lower(UnaryOpKind::Pos, operand);

    assert_eq!(result.expect("+x()"), ValueId(1));
    assert!(matches!(
        instrs.as_slice(),
        [MirInstr::LoadGlobal { name, .. }, MirInstr::Call { callee: ValueId(0), .. }] if name == "x"
    ));
}

#[rstest::rstest]
fn unary_plus_preserves_operand_error(mut unary_ast: UnaryAstFixture) {
    let span = Span::new(1, 3);
    let list = AnyNode::ListExpr(ListExpr::new(vec![]));
    let operand = unary_ast.ast.alloc_node(NodeKind::Expression, list, span);
    let (result, instrs) = unary_ast.lower(UnaryOpKind::Pos, operand);

    assert!(
        matches!(result, Err(LoweringError::UnsupportedNode { span: actual, .. }) if actual == span)
    );
    assert!(instrs.is_empty());
}

#[rstest::rstest]
fn unary_plus_returns_loaded_value(mut unary_ast: UnaryAstFixture) {
    let (result, instrs) = unary_ast.lower(UnaryOpKind::Pos, unary_ast.x);

    assert_eq!(result.expect("+x"), ValueId(0));
    assert!(matches!(instrs.as_slice(), [MirInstr::LoadGlobal { name, .. }] if name == "x"));
}

#[rstest::rstest]
#[case::bitwise_not(UnaryOpKind::BitNot, UnOpKind::BitNot)]
#[case::logical_not(UnaryOpKind::Not, UnOpKind::Not)]
#[case::unary_minus(UnaryOpKind::Neg, UnOpKind::Neg)]
fn unary_transformations_use_loaded_operand(
    mut unary_ast: UnaryAstFixture,
    #[case] operator: UnaryOpKind,
    #[case] expected: UnOpKind,
) {
    let (result, instrs) = unary_ast.lower(operator, unary_ast.x);

    assert_eq!(result.expect("unary operation"), ValueId(1));
    assert!(matches!(
        instrs.as_slice(),
        [MirInstr::LoadGlobal { name, .. }, MirInstr::UnOp { op, operand: ValueId(0), .. }]
            if name == "x" && *op == expected
    ));
}
