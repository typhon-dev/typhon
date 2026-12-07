//! Control flow statement parsing (if, while, for, break, continue, return).

use typhon_ast::nodes::{
    AnyNode,
    AsyncForStmt,
    BreakStmt,
    ContinueStmt,
    ForStmt,
    IfStmt,
    NodeID,
    NodeKind,
    ReturnStmt,
    WhileStmt,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::context::{Context, ContextType};
use crate::parser::{Parse, Parser};

impl Parse for AsyncForStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.skip();
        parser.expect(TokenKind::For)?;

        parser.context_stack.push(Context::new(
            ContextType::Loop,
            None,
            parser.context_stack.current_indent_level(),
        ));

        let target = parser.parse_for_target()?;
        parser.expect(TokenKind::In)?;
        let iter = parser.parse_expression()?;
        let body = parser.parse_block()?;

        let else_body = if parser.consume(TokenKind::Else).is_ok() {
            let body = parser.parse_block()?;
            if parser.check(TokenKind::Dedent) {
                parser.skip();
            }
            Some(body)
        } else {
            None
        };

        let end_pos = match &else_body {
            Some(stmts) if !stmts.is_empty() => {
                let last_stmt = stmts.last().unwrap();
                parser.get_node_span(*last_stmt)?.end
            }
            _ => {
                if body.is_empty() {
                    parser.get_node_span(iter)?.end
                } else {
                    let last_stmt = body.last().unwrap();
                    parser.get_node_span(*last_stmt)?.end
                }
            }
        };

        let span = Span::new(start_pos, end_pos);
        let mut async_for_stmt = Self::new(NodeID::placeholder(), target, iter, body.clone(), span);

        if let Some(else_stmts) = else_body.clone() {
            async_for_stmt = async_for_stmt.with_else_body(else_stmts);
        }

        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::AsyncForStmt(async_for_stmt), span);

        parser.set_parent(target, node_id);
        parser.set_parent(iter, node_id);

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        if let Some(stmts) = &else_body {
            for stmt in stmts {
                parser.set_parent(*stmt, node_id);
            }
        }

        drop(parser.context_stack.pop());

        Ok(node_id)
    }
}

impl Parse for BreakStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let token = parser.current_token().clone();
        let span = parser.token_to_span(&token);

        parser.skip();

        let break_stmt = Self::new(NodeID::placeholder(), span);
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::BreakStmt(break_stmt), span);

        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for ContinueStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let token = parser.current_token().clone();
        let span = parser.token_to_span(&token);

        parser.skip();

        let continue_stmt = Self::new(NodeID::placeholder(), span);
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::ContinueStmt(continue_stmt), span);

        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for ForStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.skip();

        parser.context_stack.push(Context::new(
            ContextType::Loop,
            None,
            parser.context_stack.current_indent_level(),
        ));

        let target = parser.parse_for_target()?;
        parser.expect(TokenKind::In)?;
        let iter = parser.parse_expression()?;
        let body = parser.parse_block()?;

        let else_body = if parser.consume(TokenKind::Else).is_ok() {
            let body = parser.parse_block()?;
            if parser.check(TokenKind::Dedent) {
                parser.skip();
            }
            Some(body)
        } else {
            None
        };

        let end_pos = match &else_body {
            Some(stmts) if !stmts.is_empty() => {
                let last_stmt = stmts.last().unwrap();
                parser.get_node_span(*last_stmt)?.end
            }
            _ => {
                if body.is_empty() {
                    parser.get_node_span(iter)?.end
                } else {
                    let last_stmt = body.last().unwrap();
                    parser.get_node_span(*last_stmt)?.end
                }
            }
        };

        let span = Span::new(start_pos, end_pos);
        let mut for_stmt = Self::new(NodeID::placeholder(), target, iter, body.clone(), span);

        if let Some(else_stmts) = else_body.clone() {
            for_stmt = for_stmt.with_else_body(else_stmts);
        }

        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::ForStmt(for_stmt), span);

        parser.set_parent(target, node_id);
        parser.set_parent(iter, node_id);

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        if let Some(stmts) = &else_body {
            for stmt in stmts {
                parser.set_parent(*stmt, node_id);
            }
        }

        drop(parser.context_stack.pop());

        Ok(node_id)
    }
}

impl Parse for IfStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.skip();

        parser.context_stack.push(Context::new(
            ContextType::Conditional,
            None,
            parser.context_stack.current_indent_level(),
        ));

        let condition = parser.parse_expression()?;
        let body = parser.parse_block()?;

        parser.skip_if(&[TokenKind::Dedent]);
        parser.skip_newlines();

        let mut elif_branches = Vec::new();
        while parser.check(TokenKind::Elif) {
            parser.skip();

            let elif_condition = parser.parse_expression()?;
            let elif_body = parser.parse_block()?;

            elif_branches.push((elif_condition, elif_body));

            parser.skip_if(&[TokenKind::Dedent]);
            parser.skip_newlines();
        }

        let else_body = if parser.consume(TokenKind::Else).is_ok() {
            let body = parser.parse_block()?;
            parser.skip_if(&[TokenKind::Dedent]);
            Some(body)
        } else {
            None
        };

        let end_pos = match &else_body {
            Some(stmts) if !stmts.is_empty() => {
                let last_stmt = stmts.last().unwrap();
                parser.get_node_span(*last_stmt)?.end
            }
            _ if !elif_branches.is_empty() => {
                let (_, stmts) = elif_branches.last().unwrap();
                if stmts.is_empty() {
                    if body.is_empty() {
                        parser.get_node_span(condition)?.end
                    } else {
                        let last_stmt = body.last().unwrap();
                        parser.get_node_span(*last_stmt)?.end
                    }
                } else {
                    let last_stmt = stmts.last().unwrap();
                    parser.get_node_span(*last_stmt)?.end
                }
            }
            _ => {
                if body.is_empty() {
                    parser.get_node_span(condition)?.end
                } else {
                    let last_stmt = body.last().unwrap();
                    parser.get_node_span(*last_stmt)?.end
                }
            }
        };

        let span = Span::new(start_pos, end_pos);
        let if_stmt = Self::new(
            condition,
            body.clone(),
            elif_branches.clone(),
            else_body.clone(),
            NodeID::placeholder(),
            span,
        );

        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::IfStmt(if_stmt), span);

        parser.set_parent(condition, node_id);

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        for (cond, stmts) in &elif_branches {
            parser.set_parent(*cond, node_id);
            for stmt in stmts {
                parser.set_parent(*stmt, node_id);
            }
        }

        if let Some(stmts) = &else_body {
            for stmt in stmts {
                parser.set_parent(*stmt, node_id);
            }
        }

        drop(parser.context_stack.pop());

        Ok(node_id)
    }
}

impl Parse for ReturnStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.skip();

        let value = if parser.check(TokenKind::Newline)
            || parser.check(TokenKind::Semicolon)
            || parser.check(TokenKind::EndOfFile)
        {
            None
        } else {
            Some(parser.parse_expression()?)
        };

        let end_pos = match value {
            Some(val) => parser.get_node_span(val)?.end,
            None => start_pos + 6,
        };

        let span = Span::new(start_pos, end_pos);
        let return_stmt = Self::new(value, NodeID::placeholder(), span);

        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::ReturnStmt(return_stmt), span);

        if let Some(val) = value {
            parser.set_parent(val, node_id);
        }

        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for WhileStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.skip();

        parser.context_stack.push(Context::new(
            ContextType::Loop,
            None,
            parser.context_stack.current_indent_level(),
        ));

        let condition = parser.parse_expression()?;
        let body = parser.parse_block()?;

        let else_body = if parser.consume(TokenKind::Else).is_ok() {
            let body = parser.parse_block()?;
            if parser.check(TokenKind::Dedent) {
                parser.skip();
            }
            Some(body)
        } else {
            None
        };

        let end_pos = match &else_body {
            Some(stmts) if !stmts.is_empty() => {
                let last_stmt = stmts.last().unwrap();
                parser.get_node_span(*last_stmt)?.end
            }
            _ => {
                if body.is_empty() {
                    parser.get_node_span(condition)?.end
                } else {
                    let last_stmt = body.last().unwrap();
                    parser.get_node_span(*last_stmt)?.end
                }
            }
        };

        let span = Span::new(start_pos, end_pos);
        let mut while_stmt = Self::new(NodeID::placeholder(), condition, body.clone(), span);

        if let Some(else_stmts) = else_body.clone() {
            while_stmt = while_stmt.with_else_body(else_stmts);
        }

        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::WhileStmt(while_stmt), span);

        parser.set_parent(condition, node_id);

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        if let Some(stmts) = &else_body {
            for stmt in stmts {
                parser.set_parent(*stmt, node_id);
            }
        }

        drop(parser.context_stack.pop());

        Ok(node_id)
    }
}
