//! A terminating `while`/`else` suite must not manufacture a fallthrough path.

#[path = "fixtures/module.rs"]
pub mod fixtures;

use fixtures::ast;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::expressions::{LiteralExpr, LiteralValue, VariableExpr};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_ast::statements::{ContinueStmt, ReturnStmt, WhileStmt};
use typhon_mir::instr::{MirConst, MirOp, Terminator};
use typhon_mir_builder::context::LoweringContext;
use typhon_source::types::Span;

#[rstest::rstest]
#[case::body_returns(false)]
#[case::body_continues(true)]
fn exhaustion_returns_without_fallthrough(mut ast: Ast, #[case] repeats: bool) {
    let span = Span::default();
    let guard = VariableExpr::new(ast.intern("guard"));
    let test = ast.alloc_node(NodeKind::Expression, AnyNode::VariableExpr(guard), span);
    let [early, exhausted] = [1, 42].map(|value| {
        let literal = LiteralExpr::new(LiteralValue::Int(value), ast.intern(value.to_string()));
        let id = ast.alloc_node(NodeKind::Expression, AnyNode::LiteralExpr(literal), span);

        ast.alloc_node(NodeKind::Statement, AnyNode::ReturnStmt(ReturnStmt::new(Some(id))), span)
    });
    let body = if repeats {
        ast.alloc_node(NodeKind::Statement, AnyNode::ContinueStmt(ContinueStmt::new()), span)
    } else {
        early
    };
    let statement = WhileStmt::new(test, vec![body]).with_else_body(vec![exhausted]);
    let loop_id = ast.alloc_node(NodeKind::Statement, AnyNode::WhileStmt(statement), span);
    let function = FunctionDecl::new(ast.intern("choose"), vec![], vec![loop_id]);
    let root = ast.alloc_node(NodeKind::Declaration, AnyNode::FunctionDecl(function), span);
    let mut context = LoweringContext::new(&ast, "loops".to_owned());

    context.lower_function(root).unwrap();

    let blocks = &context.module().functions[0].blocks;
    let Terminator::Branch(header) = blocks[0].terminator else { panic!("expected loop header") };
    let Terminator::CondBranch { then_block, else_block, .. } =
        blocks[header.0 as usize].terminator
    else {
        panic!("expected loop test")
    };
    let exhaustion = &blocks[else_block.0 as usize];
    let result = &exhaustion.instrs[0];

    assert!(matches!(result.op(), MirOp::Const(MirConst::Int(42))));
    assert!(matches!(exhaustion.terminator, Terminator::Return(id) if id == result.result()));
    assert!(
        !blocks
            .iter()
            .flat_map(|block| &block.instrs)
            .any(|instr| matches!(instr.op(), MirOp::Const(MirConst::None)))
    );

    let body = &blocks[then_block.0 as usize];

    if repeats {
        assert!(matches!(body.terminator, Terminator::Branch(id) if id == header));
    } else {
        assert!(matches!(body.terminator, Terminator::Return(Some(_))));
    }
}
