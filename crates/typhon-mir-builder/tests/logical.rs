//! Mixed logical chains branch on the guard without returning or retesting it.

#[path = "fixtures/module.rs"]
pub mod fixtures;

use fixtures::ast;
use typhon_ast::ast::Ast;
use typhon_ast::expressions::{BinaryOpExpr, BinaryOpKind, VariableExpr};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::instr::{MirOp, Terminator};
use typhon_mir::types::MirType;
use typhon_mir_builder::context::LoweringContext;
use typhon_source::types::Span;

#[rstest::rstest]
#[case::and_then_or(BinaryOpKind::And, BinaryOpKind::Or)]
#[case::or_then_and(BinaryOpKind::Or, BinaryOpKind::And)]
fn mixed_chain(mut ast: Ast, #[case] inner: BinaryOpKind, #[case] outer: BinaryOpKind) {
    let span = Span::default();
    let [guard, middle, last] = ["guard", "middle", "last"].map(|name| {
        let variable = VariableExpr::new(ast.intern(name));

        ast.alloc_node(NodeKind::Expression, AnyNode::VariableExpr(variable), span)
    });
    let mut binary = |op, left, right| {
        let expression = BinaryOpExpr::new(op, left, right);

        ast.alloc_node(NodeKind::Expression, AnyNode::BinaryOpExpr(expression), span)
    };
    let pair = binary(inner, guard, middle);
    let root = binary(outer, pair, last);
    let mut context = LoweringContext::new(&ast, "logical".to_owned());
    let mut builder =
        FunctionBuilder::new("choose".to_owned(), vec![], MirType::Object { type_id: None });
    let entry = builder.create_block();

    builder.switch_to_block(entry);
    context.set_current_function(Some(builder));

    let result = context.lower_expr(root).unwrap();
    let function = context.take_current_function().unwrap().build();
    let blocks = &function.blocks;
    let first = &blocks[entry.0 as usize];
    let Terminator::CondBranch { condition, then_block, else_block } = first.terminator else {
        panic!("missing guard branch");
    };
    let (second, third) = if inner == BinaryOpKind::And {
        (then_block, else_block)
    } else {
        (else_block, then_block)
    };
    let middle = &blocks[second.0 as usize];
    let last = &blocks[third.0 as usize];
    let Terminator::Branch(join) = last.terminator else {
        panic!("last operand must not be tested")
    };
    let Terminator::CondBranch { condition: test, then_block, else_block } = middle.terminator
    else {
        panic!("missing middle branch");
    };
    let phi = &blocks[join.0 as usize].instrs[0];
    let MirOp::Phi { incoming, .. } = phi.op() else { panic!("missing operand join") };

    assert_eq!(blocks.len(), 4);
    assert_eq!(first.instrs[0].result(), Some(condition));
    assert_eq!(middle.instrs[0].result(), Some(test));
    assert!(matches!(first.instrs[0].op(), MirOp::LoadGlobal { name, .. } if name == "guard"));
    assert!(matches!(middle.instrs[0].op(), MirOp::LoadGlobal { name, .. } if name == "middle"));
    assert!(matches!(last.instrs[0].op(), MirOp::LoadGlobal { name, .. } if name == "last"));
    assert_eq!(
        (then_block, else_block),
        if outer == BinaryOpKind::Or { (join, third) } else { (third, join) }
    );
    assert_eq!(incoming, &[(second, test), (third, last.instrs[0].result().unwrap())]);
    assert_eq!(phi.result(), Some(result));
}
