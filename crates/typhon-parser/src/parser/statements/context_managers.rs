//! Context manager statement parsing (with, async with).

use typhon_ast::nodes::{AnyNode, AsyncWithStmt, NodeID, NodeKind, WithStmt};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for AsyncWithStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;

        parser.skip();
        parser.expect(TokenKind::With)?;

        let mut items = Vec::new();

        loop {
            let context_expr = parser.parse_expression()?;

            let target = if parser.check(TokenKind::As) {
                parser.skip();
                Some(parser.parse_expression()?)
            } else {
                None
            };

            items.push((context_expr, target));

            if parser.check(TokenKind::Comma) {
                parser.skip();
                continue;
            }

            break;
        }

        let body = parser.parse_block()?;

        let end_pos = if body.is_empty() {
            parser.current_token().span.end
        } else {
            let last_stmt = body.last().unwrap();
            parser.get_node_span(*last_stmt)?.end
        };

        let span = Span::new(start_pos, end_pos);
        let items_clone = items.clone();
        let async_with = Self::new(items, body.clone(), NodeID::placeholder(), span);
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::AsyncWithStmt(async_with), span);

        for (context_expr, target_opt) in &items_clone {
            parser.set_parent(*context_expr, node_id);

            if let Some(target) = target_opt {
                parser.set_parent(*target, node_id);
            }
        }

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        Ok(node_id)
    }
}

impl Parse for WithStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;

        parser.skip();

        let mut items = Vec::new();

        loop {
            let context_expr = parser.parse_expression()?;

            let target = if parser.check(TokenKind::As) {
                parser.skip();
                Some(parser.parse_expression()?)
            } else {
                None
            };

            items.push((context_expr, target));

            if parser.check(TokenKind::Comma) {
                parser.skip();
                continue;
            }

            break;
        }

        let body = parser.parse_block()?;

        let end_pos = if body.is_empty() {
            parser.current_token().span.start
        } else {
            let last_stmt = body.last().unwrap();
            parser.get_node_span(*last_stmt)?.end
        };

        let span = Span::new(start_pos, end_pos);
        let items_clone = items.clone();
        let with_stmt = Self::new(items_clone, body.clone(), NodeID::placeholder(), span);
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::WithStmt(with_stmt), span);

        for (context_expr, target_opt) in &items {
            parser.set_parent(*context_expr, node_id);

            if let Some(target) = target_opt {
                parser.set_parent(*target, node_id);
            }
        }

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        Ok(node_id)
    }
}
