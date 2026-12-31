//! Annotated subscription evaluation with and without a store.

#[path = "fixtures/module.rs"]
pub mod fixtures;

use fixtures::ast;
use typhon_ast::ast::Ast;
use typhon_ast::expressions::{SubscriptionExpr, VariableExpr};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_ast::statements::AnnotatedAssignmentStmt;
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::instr::MirOp;
use typhon_mir::types::MirType;
use typhon_mir_builder::context::LoweringContext;
use typhon_source::types::Span;

#[rstest::rstest]
#[case::annotation_only(false, &["items", "index"])]
#[case::store(true, &["value", "items", "index"])]
fn evaluates_subscription_operands(
    mut ast: Ast,
    #[case] initialized: bool,
    #[case] expected: &[&str],
) {
    let span = Span::default();
    let [items, index, annotation, value] = ["items", "index", "int", "value"].map(|name| {
        let variable = VariableExpr::new(ast.intern(name));

        ast.alloc_node(NodeKind::Expression, AnyNode::VariableExpr(variable), span)
    });
    let subscript = SubscriptionExpr::new(items, index);
    let target = ast.alloc_node(NodeKind::Expression, AnyNode::SubscriptionExpr(subscript), span);
    let statement = AnnotatedAssignmentStmt::new(target, annotation, initialized.then_some(value));
    let id = ast.alloc_node(NodeKind::Statement, AnyNode::AnnotatedAssignmentStmt(statement), span);
    let mut context = LoweringContext::new(&ast, "annotations".to_owned());
    let mut builder = FunctionBuilder::new("update".to_owned(), vec![], MirType::None);
    let entry = builder.create_block();

    builder.switch_to_block(entry);
    context.set_current_function(Some(builder));
    context.lower_stmt(id).unwrap();

    let function = context.take_current_function().unwrap().build();
    let instructions = &function.blocks[0].instrs;
    let names = instructions
        .iter()
        .filter_map(|inst| match inst.op() {
            MirOp::LoadGlobal { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert_eq!(names, expected);
    assert_eq!(instructions.len(), expected.len() + usize::from(initialized));
    assert_eq!(matches!(instructions.last().unwrap().op(), MirOp::SetItem { .. }), initialized);
}
