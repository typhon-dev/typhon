//! Access expression parsing.

use typhon_ast::expressions::{AttributeExpr, SliceExpr, SubscriptionExpr, TupleExpr};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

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

    /// A missing bound ends at its colon, not at the next delimiter.
    fn parse_slice_bound(&mut self) -> ParseResult<(Option<NodeId>, usize)> {
        let colon = self.consume(TokenKind::Colon)?;

        if self.matches(&[TokenKind::Colon, TokenKind::Comma, TokenKind::RightBracket]) {
            return Ok((None, colon.span().end));
        }

        if self.check(TokenKind::Star) {
            return Err(self.error("Cannot unpack a slice bound"));
        }

        let bound = self.parse_expression()?;

        Ok((Some(bound), self.get_node_span(bound)?.end))
    }

    /// A comma or a lone starred item makes the index a tuple.
    fn parse_subscript_index(&mut self) -> ParseResult<NodeId> {
        let starred = self.check(TokenKind::Star);
        let first = self.parse_subscript_item()?;

        if !starred && !self.check(TokenKind::Comma) {
            return Ok(first);
        }

        let mut elements = vec![first];
        let mut span = self.get_node_span(first)?;

        while self.check(TokenKind::Comma) {
            span.end = self.consume(TokenKind::Comma)?.span().end;

            if self.check(TokenKind::RightBracket) {
                break;
            }

            let item = self.parse_subscript_item()?;

            span.end = self.get_node_span(item)?.end;
            elements.push(item);
        }

        Ok(self.alloc_linked_expr(AnyNode::TupleExpr(TupleExpr::new(elements)), span))
    }

    /// Parse one index or slice before deciding whether the subscription needs a tuple.
    fn parse_subscript_item(&mut self) -> ParseResult<NodeId> {
        if self.check(TokenKind::Star) {
            return self.parse_starred_expr(TokenKind::Star);
        }

        let start = self.current_token().span().start;
        let lower = if self.check(TokenKind::Colon) {
            None
        } else {
            let index = self.parse_expression()?;

            if !self.check(TokenKind::Colon) {
                return Ok(index);
            }

            Some(index)
        };
        let (upper, upper_end) = self.parse_slice_bound()?;
        let (step, end) = if self.check(TokenKind::Colon) {
            self.parse_slice_bound()?
        } else {
            (None, upper_end)
        };
        let slice = SliceExpr::new(lower, upper, step);
        let id =
            self.alloc_node(NodeKind::Expression, AnyNode::SliceExpr(slice), Span::new(start, end));

        for child in [lower, upper, step].into_iter().flatten() {
            self.set_parent(child, id);
        }

        Ok(id)
    }

    /// Keep the closing bracket in the subscription span but out of its index.
    pub(super) fn parse_subscription_expr_with_lhs(
        &mut self,
        object: NodeId,
    ) -> ParseResult<NodeId> {
        let start = self.get_node_span(object)?.start;

        self.expect(TokenKind::LeftBracket)?;

        let index = self.parse_subscript_index()?;
        let end = self.consume(TokenKind::RightBracket)?.span().end;
        let subscription = SubscriptionExpr::new(object, index);
        let id = self.alloc_node(
            NodeKind::Expression,
            AnyNode::SubscriptionExpr(subscription),
            Span::new(start, end),
        );

        self.set_parent(object, id);
        self.set_parent(index, id);

        Ok(id)
    }
}
