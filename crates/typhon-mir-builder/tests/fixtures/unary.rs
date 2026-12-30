//! Construct unary expressions directly in an AST without running the frontend.

use typhon_ast::ast::Ast;
use typhon_ast::expressions::{UnaryOpExpr, UnaryOpKind, VariableExpr};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_mir::block::BasicBlock;
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::instr::{MirInstr, ValueId};
use typhon_mir::types::MirType;
use typhon_mir_builder::context::LoweringContext;
use typhon_mir_builder::error::LoweringResult;
use typhon_source::types::Span;

/// An expression arena with a variable usable as an operand or callee.
pub(crate) struct UnaryAstFixture {
    pub(crate) ast: Ast,
    pub(crate) x: NodeId,
}

impl UnaryAstFixture {
    /// Lower one unary expression and retain its instructions even on failure.
    pub(crate) fn lower(
        &mut self,
        op: UnaryOpKind,
        operand: NodeId,
    ) -> (LoweringResult<ValueId>, Vec<MirInstr>) {
        let unary = AnyNode::UnaryOpExpr(UnaryOpExpr::new(op, operand));
        let root = self.ast.alloc_node(NodeKind::Expression, unary, Span::default());
        let mut context = LoweringContext::new(&self.ast, "unary".to_string());
        let mut builder = FunctionBuilder::new("evaluate".to_string(), vec![], MirType::Int);
        let entry = builder.create_block();

        builder.switch_to_block(entry);
        context.set_current_function(Some(builder));

        let result = context.lower_expr(root);
        let function = context.take_current_function().expect("active function").build();
        let [block]: [BasicBlock; 1] = function.blocks.try_into().expect("one straight-line block");

        (result, block.instrs)
    }
}

/// Create an independent arena containing the variable `x`.
#[rstest::fixture]
pub(crate) fn unary_ast() -> UnaryAstFixture {
    let mut ast = Ast::new();
    let name = ast.intern("x");
    let variable = AnyNode::VariableExpr(VariableExpr::new(name));
    let x = ast.alloc_node(NodeKind::Expression, variable, Span::default());

    UnaryAstFixture { ast, x }
}
