//! Control-flow statement lowering.

use typhon_ast::node::NodeId;
use typhon_ast::statements::{BreakStmt, ContinueStmt, ForStmt, IfStmt, ReturnStmt, WhileStmt};
use typhon_mir::instr::{BasicBlockId, MirConst, MirOp, Terminator};
use typhon_source::types::Span;

use crate::context::{LoopContext, LoweringContext};
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl LoweringContext<'_, '_> {
    /// Do not synthesize a fallthrough (and implicit None return) when every arm terminates.
    fn join_fallthrough(&mut self, continuation: &mut Option<BasicBlockId>) -> LoweringResult<()> {
        if !self.is_current_block_terminated() {
            let target = *continuation.get_or_insert_with(|| self.new_block());

            self.current_function()?.set_terminator(Terminator::Branch(target));
        }

        Ok(())
    }
}

impl Lower<BreakStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeId, _statement: &BreakStmt) -> LoweringResult<()> {
        let span = self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span);
        let break_block = self.break_target(span)?;
        let builder = self.current_function()?;

        builder.set_terminator(Terminator::Branch(break_block));

        Ok(())
    }
}

impl Lower<ContinueStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeId, _statement: &ContinueStmt) -> LoweringResult<()> {
        let span = self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span);
        let loop_ctx =
            self.current_loop().map_err(|_| LoweringError::ContinueOutsideLoop { span })?;
        let continue_block = loop_ctx.continue_block;
        let builder = self.current_function()?;

        builder.set_terminator(Terminator::Branch(continue_block));

        Ok(())
    }
}

impl Lower<ForStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeId, _statement: &ForStmt) -> LoweringResult<()> {
        let span = self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span);

        Err(LoweringError::UnsupportedNode {
            node_kind: "For loop (requires iterator protocol and exception handling)".to_string(),
            span,
        })
    }
}

impl Lower<IfStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, _node_id: NodeId, statement: &IfStmt) -> LoweringResult<()> {
        let then_block = self.new_block();
        let else_block = self.new_block();
        let mut continuation = None;

        self.lower_condition(statement.condition, then_block, else_block)?;
        self.current_function()?.switch_to_block(then_block);

        self.lower_body(&statement.body)?;

        self.join_fallthrough(&mut continuation)?;

        let builder = self.current_function()?;

        builder.switch_to_block(else_block);

        for (elif_cond, elif_body) in &statement.elif_branches {
            let elif_then = self.new_block();
            let next_elif_or_else = self.new_block();

            self.lower_condition(*elif_cond, elif_then, next_elif_or_else)?;
            self.current_function()?.switch_to_block(elif_then);

            self.lower_body(elif_body)?;

            self.join_fallthrough(&mut continuation)?;

            let builder = self.current_function()?;

            builder.switch_to_block(next_elif_or_else);
        }

        if let Some(else_body) = &statement.else_body {
            self.lower_body(else_body)?;
        }

        self.join_fallthrough(&mut continuation)?;

        if let Some(block) = continuation {
            self.current_function()?.switch_to_block(block);
        }

        Ok(())
    }
}

impl Lower<ReturnStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, _node_id: NodeId, statement: &ReturnStmt) -> LoweringResult<()> {
        // A bare return produces the same Typhon value as falling off the end of a function.
        let value = match statement.value {
            Some(value_id) => self.lower_expr(value_id)?,
            None => self.current_function()?.emit_value(MirOp::Const(MirConst::None)),
        };

        self.current_function()?.set_terminator(Terminator::Return(Some(value)));

        Ok(())
    }
}

impl Lower<WhileStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, _node_id: NodeId, statement: &WhileStmt) -> LoweringResult<()> {
        let header_block = self.new_block();
        let body_block = self.new_block();
        let exit_block = self.new_block();
        let exhausted = statement.else_body.as_ref().map_or(exit_block, |_| self.new_block());
        let builder = self.current_function()?;

        builder.set_terminator(Terminator::Branch(header_block));
        builder.switch_to_block(header_block);

        self.lower_condition(statement.test, body_block, exhausted)?;
        self.current_function()?.switch_to_block(body_block);
        self.push_loop_context(LoopContext {
            continue_block: header_block,
            break_block: exit_block,
        });

        let body = self.lower_body(&statement.body);
        let has_break = self.current_loop_has_break();

        self.pop_loop_context();
        body?;

        if !self.is_current_block_terminated() {
            let builder = self.current_function()?;

            builder.set_terminator(Terminator::Branch(header_block));
        }

        if let Some(else_body) = &statement.else_body {
            self.current_function()?.switch_to_block(exhausted);
            self.lower_body(else_body)?;

            if !self.is_current_block_terminated() {
                self.current_function()?.set_terminator(Terminator::Branch(exit_block));
            } else if !has_break {
                // No path continues past this loop. Keep the final terminator selected.
                return Ok(());
            }
        }

        self.current_function()?.switch_to_block(exit_block);

        Ok(())
    }
}
