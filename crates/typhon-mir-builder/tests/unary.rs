//! Unary expression lowering from constructed AST nodes to MIR.

#[path = "fixtures/unary.rs"]
pub mod fixtures;

use fixtures::{UnaryAstFixture, unary_ast};
use typhon_ast::expressions::{CallExpr, ListExpr, UnaryOpKind};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_mir::instr::{MirOp, UnOpKind, ValueId};
use typhon_mir_builder::error::LoweringError;
use typhon_source::types::Span;

#[rstest::rstest]
fn unary_plus_evaluates_call_once(mut unary_ast: UnaryAstFixture) {
    let call = AnyNode::CallExpr(CallExpr::new(unary_ast.x, vec![], vec![]));
    let operand = unary_ast.ast.alloc_node(NodeKind::Expression, call, Span::default());
    let (result, instrs) = unary_ast.lower(UnaryOpKind::Pos, operand);
    let [load, transform] = instrs.as_slice() else {
        panic!("unexpected instructions: {instrs:?}")
    };

    assert!(matches!(load.op(), MirOp::LoadGlobal { name, .. } if name == "x"));
    assert_eq!(load.result(), Some(ValueId(0)));
    assert!(matches!(transform.op(), MirOp::Call { callee, .. } if Some(*callee) == load.result()));
    assert_eq!(transform.result(), Some(ValueId(1)));
    assert_eq!(Some(result.expect("+x()")), transform.result());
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
    let [load] = instrs.as_slice() else { panic!("unexpected instructions: {instrs:?}") };

    assert!(matches!(load.op(), MirOp::LoadGlobal { name, .. } if name == "x"));
    assert_eq!(load.result(), Some(ValueId(0)));
    assert_eq!(Some(result.expect("+x")), load.result());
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
    let [load, transform] = instrs.as_slice() else {
        panic!("unexpected instructions: {instrs:?}")
    };

    assert!(matches!(load.op(), MirOp::LoadGlobal { name, .. } if name == "x"));
    assert_eq!(load.result(), Some(ValueId(0)));
    assert!(matches!(transform.op(), MirOp::UnOp { op, operand, .. }
            if *op == expected && Some(*operand) == load.result()));
    assert_eq!(transform.result(), Some(ValueId(1)));
    assert_eq!(Some(result.expect("unary operation")), transform.result());
}
