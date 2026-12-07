//! Error handling statement parsing (try, except, raise).

use typhon_ast::nodes::{
    AnyNode,
    ExceptHandler,
    NodeID,
    NodeKind,
    RaiseStmt,
    TryStmt,
    VariableExpr,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for ExceptHandler {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.expect(TokenKind::Except)?;

        let exception_type =
            if parser.check(TokenKind::Colon) { None } else { Some(parser.parse_expression()?) };

        let name = if parser.consume(TokenKind::As).is_ok() {
            if parser.check(TokenKind::Identifier) {
                let name_token = parser.current_token();
                let name_str = name_token.lexeme.to_string();
                let var_span = parser.token_to_span(name_token);
                let variable = VariableExpr::new(name_str, NodeID::placeholder(), var_span);
                let var_node_id = parser.ast.alloc_node(
                    NodeKind::Expression,
                    AnyNode::VariableExpr(variable),
                    var_span,
                );

                parser.skip();
                Some(var_node_id)
            } else {
                let token = parser.current_token();
                let span = parser.token_to_span(token);

                return Err(ParseError::unexpected_token(
                    token.kind,
                    vec![TokenKind::Identifier],
                    span.into(),
                ));
            }
        } else {
            None
        };

        let body = parser.parse_block()?;

        let end_pos = if body.is_empty() {
            parser.current_token().span.start
        } else {
            let last_stmt = body.last().unwrap();
            parser.get_node_span(*last_stmt)?.end
        };

        let span = Span::new(start_pos, end_pos);
        let mut handler = Self::new(NodeID::placeholder(), body.clone(), span);

        if let Some(exc_type) = exception_type {
            handler = handler.with_exception_type(exc_type);
        }

        if let Some(name_id) = name {
            handler = handler.with_name(name_id);
        }

        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::ExceptHandler(handler), span);

        if let Some(exc_type) = exception_type {
            parser.set_parent(exc_type, node_id);
        }

        if let Some(name_id) = name {
            parser.set_parent(name_id, node_id);
        }

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        Ok(node_id)
    }
}

impl Parse for RaiseStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.skip();

        let exception =
            if parser.matches(&[TokenKind::Newline, TokenKind::Semicolon, TokenKind::EndOfFile]) {
                None
            } else {
                Some(parser.parse_expression()?)
            };

        let cause = if parser.consume(TokenKind::From).is_ok() {
            Some(parser.parse_expression()?)
        } else {
            None
        };

        let end_pos = if let Some(c) = cause {
            parser.get_node_span(c)?.end
        } else if let Some(exc) = exception {
            parser.get_node_span(exc)?.end
        } else {
            start_pos + 5
        };

        let span = Span::new(start_pos, end_pos);
        let raise_stmt =
            Self::new(NodeID::placeholder(), span).with_cause(cause).with_exception(exception);

        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::RaiseStmt(raise_stmt), span);

        if let Some(exc) = exception {
            parser.set_parent(exc, node_id);
        }

        if let Some(cause) = cause {
            parser.set_parent(cause, node_id);
        }

        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for TryStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.skip();

        let body = parser.parse_block()?;

        parser.skip_if(&[TokenKind::Dedent]);
        parser.skip_newlines();

        let mut handlers = Vec::new();

        if !parser.check(TokenKind::Except) {
            let token = parser.current_token();
            let span = parser.token_to_span(token);

            return Err(ParseError::unexpected_token(
                token.kind,
                vec![TokenKind::Except],
                span.into(),
            ));
        }

        while parser.check(TokenKind::Except) {
            let handler = parser.parse::<ExceptHandler>()?;
            handlers.push(handler);

            parser.skip_if(&[TokenKind::Dedent]);
            parser.skip_newlines();
        }

        let else_body = if parser.consume(TokenKind::Else).is_ok() {
            let body = parser.parse_block()?;
            parser.skip_if(&[TokenKind::Dedent]);
            parser.skip_newlines();
            Some(body)
        } else {
            None
        };

        let finally_body = if parser.consume(TokenKind::Finally).is_ok() {
            let body = parser.parse_block()?;
            parser.skip_if(&[TokenKind::Dedent]);
            Some(body)
        } else {
            None
        };

        let end_pos = if let Some(ref finally_stmts) = finally_body {
            if finally_stmts.is_empty() {
                parser.current_token().span.start
            } else {
                let last_stmt = finally_stmts.last().unwrap();
                parser.get_node_span(*last_stmt)?.end
            }
        } else if let Some(ref else_stmts) = else_body {
            if else_stmts.is_empty() {
                parser.current_token().span.start
            } else {
                let last_stmt = else_stmts.last().unwrap();
                parser.get_node_span(*last_stmt)?.end
            }
        } else if !handlers.is_empty() {
            let last_handler = handlers.last().unwrap();
            parser.get_node_span(*last_handler)?.end
        } else if body.is_empty() {
            parser.current_token().span.start
        } else {
            let last_stmt = body.last().unwrap();
            parser.get_node_span(*last_stmt)?.end
        };

        let span = Span::new(start_pos, end_pos);
        let mut try_stmt =
            Self::new(NodeID::placeholder(), body.clone(), handlers.clone(), span);

        if let Some(else_stmts) = else_body.clone() {
            try_stmt = try_stmt.with_else_body(else_stmts);
        }

        if let Some(finally_stmts) = finally_body.clone() {
            try_stmt = try_stmt.with_finally_body(finally_stmts);
        }

        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::TryStmt(try_stmt), span);

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        for handler in &handlers {
            parser.set_parent(*handler, node_id);
        }

        if let Some(stmts) = &else_body {
            for stmt in stmts {
                parser.set_parent(*stmt, node_id);
            }
        }

        if let Some(stmts) = &finally_body {
            for stmt in stmts {
                parser.set_parent(*stmt, node_id);
            }
        }

        Ok(node_id)
    }
}
