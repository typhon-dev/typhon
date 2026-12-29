//! Control-flow statement lowering.

use typhon_ast::node::NodeID;
use typhon_ast::statements::{BreakStmt, ContinueStmt, ForStmt, IfStmt, ReturnStmt, WhileStmt};
use typhon_mir::instr::Terminator;
use typhon_source::types::Span;

use crate::context::{LoopContext, LoweringContext};
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<BreakStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeID, _statement: &BreakStmt) -> LoweringResult<()> {
        let span = self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span);
        let loop_ctx = self.current_loop().map_err(|_| LoweringError::BreakOutsideLoop { span })?;
        let break_block = loop_ctx.break_block;
        let builder = self.current_function()?;

        builder.set_terminator(Terminator::Branch(break_block));

        Ok(())
    }
}

impl Lower<ContinueStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeID, _statement: &ContinueStmt) -> LoweringResult<()> {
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

    fn lower(&mut self, node_id: NodeID, _statement: &ForStmt) -> LoweringResult<()> {
        let span = self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span);

        Err(LoweringError::UnsupportedNode {
            node_kind: "For loop (requires iterator protocol and exception handling)".to_string(),
            span,
        })
    }
}

impl Lower<IfStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, _node_id: NodeID, statement: &IfStmt) -> LoweringResult<()> {
        let condition = self.lower_expr(statement.condition)?;
        let then_block = self.new_block();
        let else_block = self.new_block();
        let continue_block = self.new_block();
        let builder = self.current_function()?;

        builder.set_terminator(Terminator::CondBranch { condition, then_block, else_block });
        builder.switch_to_block(then_block);

        for stmt_id in &statement.body {
            self.lower_stmt(*stmt_id)?;
        }

        if !self.is_current_block_terminated() {
            let builder = self.current_function()?;

            builder.set_terminator(Terminator::Branch(continue_block));
        }

        let builder = self.current_function()?;

        builder.switch_to_block(else_block);

        if !statement.elif_branches.is_empty() {
            for (elif_idx, (elif_cond, elif_body)) in statement.elif_branches.iter().enumerate() {
                let elif_cond_val = self.lower_expr(*elif_cond)?;
                let elif_then = self.new_block();
                let next_elif_or_else = self.new_block();
                let builder = self.current_function()?;

                builder.set_terminator(Terminator::CondBranch {
                    condition: elif_cond_val,
                    then_block: elif_then,
                    else_block: next_elif_or_else,
                });
                builder.switch_to_block(elif_then);

                for stmt_id in elif_body {
                    self.lower_stmt(*stmt_id)?;
                }

                if !self.is_current_block_terminated() {
                    let builder = self.current_function()?;

                    builder.set_terminator(Terminator::Branch(continue_block));
                }

                let builder = self.current_function()?;

                builder.switch_to_block(next_elif_or_else);

                if elif_idx == statement.elif_branches.len() - 1
                    && let Some(else_body) = &statement.else_body
                {
                    for stmt_id in else_body {
                        self.lower_stmt(*stmt_id)?;
                    }
                }
            }
        } else if let Some(else_body) = &statement.else_body {
            for stmt_id in else_body {
                self.lower_stmt(*stmt_id)?;
            }
        }

        if !self.is_current_block_terminated() {
            let builder = self.current_function()?;

            builder.set_terminator(Terminator::Branch(continue_block));
        }

        let builder = self.current_function()?;

        builder.switch_to_block(continue_block);

        Ok(())
    }
}

impl Lower<ReturnStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, _node_id: NodeID, statement: &ReturnStmt) -> LoweringResult<()> {
        let value = if let Some(value_id) = statement.value {
            Some(self.lower_expr(value_id)?)
        } else {
            None
        };
        let builder = self.current_function()?;

        builder.set_terminator(Terminator::Return(value));

        Ok(())
    }
}

impl Lower<WhileStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, _node_id: NodeID, statement: &WhileStmt) -> LoweringResult<()> {
        let header_block = self.new_block();
        let body_block = self.new_block();
        let exit_block = self.new_block();

        self.push_loop_context(LoopContext {
            continue_block: header_block,
            break_block: exit_block,
        });

        let builder = self.current_function()?;

        builder.set_terminator(Terminator::Branch(header_block));
        builder.switch_to_block(header_block);

        let condition = self.lower_expr(statement.test)?;
        let builder = self.current_function()?;

        builder.set_terminator(Terminator::CondBranch {
            condition,
            then_block: body_block,
            else_block: exit_block,
        });
        builder.switch_to_block(body_block);

        for stmt_id in &statement.body {
            self.lower_stmt(*stmt_id)?;
        }

        if !self.is_current_block_terminated() {
            let builder = self.current_function()?;

            builder.set_terminator(Terminator::Branch(header_block));
        }

        self.pop_loop_context();

        let builder = self.current_function()?;

        builder.switch_to_block(exit_block);

        Ok(())
    }
}
