//! Access expression parsing.

use typhon_ast::expressions::{AttributeExpr, SliceExpr, SubscriptionExpr, TupleExpr};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use super::operators;
use crate::diagnostics::{ParseErrorBuilder, ParseResult};
use crate::parser::Parser;
impl Parser<'_> {
    /// Parse an attribute access expression with a given object expression
    pub(crate) fn parse_attribute_expr_with_lhs(&mut self, object: NodeId) -> ParseResult<NodeId> {
        let start = self
            .ast
            .get_node(object)
            .map_or_else(|| self.current_token().span().start, |node| node.span.start);

        self.expect(TokenKind::Dot)?;

        if !self.matches(&[
            TokenKind::Identifier,
            TokenKind::Match,
            TokenKind::Case,
            TokenKind::Type,
            TokenKind::Underscore,
        ]) {
            return Err(ParseErrorBuilder::new()
                .message("Expected identifier after '.'")
                .span(self.create_source_span(
                    self.current_token().span().start,
                    self.current_token().span().end,
                ))
                .build());
        }

        let attr_name = self.ast.intern(self.current_token().lexeme());
        let end = self.current_token().span().end;

        self.skip();

        let span = Span::new(start, end);
        let attribute = AttributeExpr::new(object, attr_name);
        let node_id =
            self.alloc_node(NodeKind::Expression, AnyNode::AttributeExpr(attribute), span);

        if let Some(object_node) = self.ast.get_node_mut(object) {
            object_node.parent = Some(node_id);
        }

        Ok(node_id)
    }

    /// Parse an expression but stop at slice/subscript delimiters (colons, commas, brackets)
    fn parse_expression_until_delimiter(&mut self) -> ParseResult<NodeId> {
        let mut lhs = self.parse_prefix_expr()?;

        loop {
            let op = self.current_token().kind();

            if matches!(op, TokenKind::Colon | TokenKind::Comma | TokenKind::RightBracket) {
                break;
            }

            let Some((_left_bp, right_bp)) = operators::infix_binding_power(*op) else {
                break;
            };

            lhs = match op {
                TokenKind::LeftParen => self.parse_call_expr_with_lhs(lhs)?,
                TokenKind::LeftBracket => self.parse_subscription_expr_with_lhs(lhs)?,
                TokenKind::Dot => self.parse_attribute_expr_with_lhs(lhs)?,
                TokenKind::If if self.context_stack.in_comprehension() => break,
                TokenKind::If => self.parse_ternary_expr(lhs, right_bp)?,
                _ => self.parse_binary_expr(lhs, right_bp)?,
            }
        }

        Ok(lhs)
    }

    /// Parse a slice starting from a colon (no start expression)
    fn parse_slice_from_colon(&mut self, start_pos: usize) -> ParseResult<NodeId> {
        self.skip();

        let end_expr = if self.check(TokenKind::Colon) || self.check(TokenKind::RightBracket) {
            None
        } else {
            Some(self.parse_expression_until_delimiter()?)
        };
        let stride = if self.check(TokenKind::Colon) {
            self.skip();

            if self.check(TokenKind::RightBracket) {
                None
            } else {
                Some(self.parse_expression_until_delimiter()?)
            }
        } else {
            None
        };
        let end = self.current_token().span().end;
        let span = Span::new(start_pos, end);
        let slice = SliceExpr::new(None, end_expr, stride);

        Ok(self.alloc_node(NodeKind::Expression, AnyNode::SliceExpr(slice), span))
    }

    /// Parse a slice that has a start expression
    fn parse_slice_with_start(
        &mut self,
        start_expr: NodeId,
        start_pos: usize,
    ) -> ParseResult<NodeId> {
        self.skip();

        let end_expr = if self.check(TokenKind::Colon) || self.check(TokenKind::RightBracket) {
            None
        } else {
            Some(self.parse_expression_until_delimiter()?)
        };
        let stride = if self.check(TokenKind::Colon) {
            self.skip();

            if self.check(TokenKind::RightBracket) {
                None
            } else {
                Some(self.parse_expression_until_delimiter()?)
            }
        } else {
            None
        };
        let end = self.current_token().span().end;
        let span = Span::new(start_pos, end);
        let slice = SliceExpr::new(Some(start_expr), end_expr, stride);

        Ok(self.alloc_node(NodeKind::Expression, AnyNode::SliceExpr(slice), span))
    }

    /// Parse a subscription expression with a given object expression
    pub(crate) fn parse_subscription_expr_with_lhs(
        &mut self,
        object: NodeId,
    ) -> ParseResult<NodeId> {
        let start = self
            .ast
            .get_node(object)
            .map_or_else(|| self.current_token().span().start, |node| node.span.start);

        self.expect(TokenKind::LeftBracket)?;

        let index = if self.check(TokenKind::Colon) {
            self.parse_slice_from_colon(start)?
        } else {
            let first_expr = self.parse_expression_until_delimiter()?;

            if self.check(TokenKind::Colon) {
                self.parse_slice_with_start(first_expr, start)?
            } else if self.check(TokenKind::Comma) {
                self.parse_subscription_tuple(first_expr, start)?
            } else {
                first_expr
            }
        };

        self.expect(TokenKind::RightBracket)?;

        let end = self.current_token().span().end;
        let span = Span::new(start, end);
        let subscription = SubscriptionExpr::new(object, index);
        let node_id =
            self.alloc_node(NodeKind::Expression, AnyNode::SubscriptionExpr(subscription), span);

        if let Some(object_node) = self.ast.get_node_mut(object) {
            object_node.parent = Some(node_id);
        }

        if let Some(index_node) = self.ast.get_node_mut(index) {
            index_node.parent = Some(node_id);
        }

        Ok(node_id)
    }

    /// Parse comma-separated subscription indices after their first expression.
    fn parse_subscription_tuple(
        &mut self,
        first_expr: NodeId,
        start: usize,
    ) -> ParseResult<NodeId> {
        let mut elements = vec![first_expr];

        while self.check(TokenKind::Comma) {
            self.skip();

            if self.check(TokenKind::RightBracket) {
                break;
            }

            let element = self.parse_expression_until_delimiter()?;

            elements.push(element);
        }

        let tuple_end = self.current_token().span().end;
        let tuple_span = Span::new(
            self.ast.get_node(first_expr).map_or(start, |node| node.span.start),
            tuple_end,
        );
        let tuple = TupleExpr::new(elements);

        Ok(self.alloc_node(NodeKind::Expression, AnyNode::TupleExpr(tuple), tuple_span))
    }
}
