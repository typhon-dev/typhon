//! Match statement and case pattern parsing.

use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::patterns::{MatchCase, MatchStmt};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for MatchCase {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_pos = parser.current_token().span.start;

        parser.skip();

        let pattern = parser.parse_pattern()?;
        let guard = if parser.check(TokenKind::If) {
            parser.skip();

            Some(parser.parse_expression()?)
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
        let case_stmt = Self::new(pattern, guard, body.clone());
        let node_id = parser.ast.alloc_node(NodeKind::Pattern, AnyNode::MatchCase(case_stmt), span);

        parser.set_parent(pattern, node_id);

        if let Some(guard_expr) = guard {
            parser.set_parent(guard_expr, node_id);
        }

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        Ok(node_id)
    }
}

impl Parse for MatchStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_pos = parser.current_token().span.start;

        parser.skip();

        let subject = parser.parse_expression()?;

        parser.expect(TokenKind::Colon)?;

        let mut cases = vec![];

        parser.expect(TokenKind::Newline)?;
        parser.expect(TokenKind::Indent)?;

        let indent_level = parser.context_stack.current_indent_level() + 1;

        parser.context_stack.current_mut().indent_level = indent_level;

        while !parser.check(TokenKind::Dedent) && !parser.check(TokenKind::EndOfFile) {
            if parser.check(TokenKind::Case) {
                let case = parser.parse::<MatchCase>()?;

                cases.push(case);
            } else {
                let token = parser.current_token();
                let span = parser.create_source_span(token.span.start, token.span.end);

                return Err(ParseError::unexpected_token(token.kind, vec![TokenKind::Case], span));
            }

            parser.skip_newlines();
        }

        parser.expect(TokenKind::Dedent)?;

        let end_pos = if cases.is_empty() {
            parser.current_token().span.start
        } else {
            let last_case = cases.last().unwrap();

            parser.get_node_span(*last_case)?.end
        };
        let span = Span::new(start_pos, end_pos);
        let match_stmt = Self::new(subject, cases.clone());
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::MatchStmt(match_stmt), span);

        parser.set_parent(subject, node_id);

        for case in &cases {
            parser.set_parent(*case, node_id);
        }

        Ok(node_id)
    }
}
