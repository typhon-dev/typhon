//! Special expression parsing
//!
//! This module handles parsing of:
//! - Await expressions: `await coro`
//! - Yield expressions: `yield value`, `yield from iterable`
//! - Call expressions (postfix): `func(args)`
//! - Attribute access (postfix): `obj.attr`
//! - Subscription (postfix): `obj[index]`, slices: `obj[start:stop:step]`

use typhon_ast::nodes::{
    AnyNode,
    ArgumentExpr,
    AttributeExpr,
    AwaitExpr,
    CallExpr,
    NodeID,
    NodeKind,
    SliceExpr,
    SubscriptionExpr,
    TupleExpr,
    YieldExpr,
    YieldFromExpr,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use super::operators::infix_binding_power;
use crate::diagnostics::{ParseErrorBuilder, ParseResult};
use crate::parser::{Parse, Parser};

impl Parser<'_> {
    /// Parse an attribute access expression with a given object expression
    pub(crate) fn parse_attribute_expr_with_lhs(&mut self, object: NodeID) -> ParseResult<NodeID> {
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

        let attr_name = self.current_token().lexeme().to_string();
        let end = self.current_token().span().end;

        self.skip();

        let span = Span::new(start, end);
        let attribute = AttributeExpr::new(object, attr_name, NodeID::new(0, 0), span);
        let node_id =
            self.alloc_node(NodeKind::Expression, AnyNode::AttributeExpr(attribute), span);

        if let Some(object_node) = self.ast.get_node_mut(object) {
            object_node.parent = Some(node_id);
        }

        Ok(node_id)
    }

    /// Parse a function call expression with a given function expression.
    pub(crate) fn parse_call_expr_with_lhs(&mut self, func: NodeID) -> ParseResult<NodeID> {
        let start = self
            .ast
            .get_node(func)
            .map_or_else(|| self.current_token().span().start, |node| node.span.start);

        self.expect(TokenKind::LeftParen)?;

        let mut args = Vec::new();
        let mut keywords = Vec::new();

        if !self.check(TokenKind::RightParen) {
            let arg = self.parse_expression()?;
            let arg_node = self.ast.get_node_mut(arg).unwrap().clone();

            if self.check(TokenKind::Assign) {
                self.skip();
                let value = self.parse_expression()?;

                let name = if let Some(node) = self.ast.get_node(arg) {
                    if let AnyNode::VariableExpr(var) = &node.data {
                        var.name.clone()
                    } else {
                        return Err(ParseErrorBuilder::new()
                            .message("Expected identifier for keyword argument")
                            .span(node.span.into())
                            .build());
                    }
                } else {
                    return Err(ParseErrorBuilder::new()
                        .message("Expected identifier for keyword argument")
                        .span(self.create_source_span(start, self.current_token().span().end))
                        .build());
                };

                let span = Span::new(
                    arg_node.span.start,
                    self.ast
                        .get_node(value)
                        .map_or_else(|| self.current_token().span().end, |node| node.span.end),
                );

                let argument = ArgumentExpr::new(name, value, NodeID::new(0, 0), span);
                let arg_id =
                    self.alloc_node(NodeKind::Expression, AnyNode::ArgumentExpr(argument), span);
                keywords.push(arg_id);
            } else {
                args.push(arg);
            }

            while self.check(TokenKind::Comma) {
                self.skip();

                if self.check(TokenKind::RightParen) {
                    break;
                }

                let arg = self.parse_expression()?;

                if self.check(TokenKind::Assign) {
                    self.skip();
                    let value = self.parse_expression()?;

                    let arg_node = self.ast.get_node(arg).ok_or_else(|| {
                        ParseErrorBuilder::new()
                            .message("Expected identifier for keyword argument")
                            .span(self.create_source_span(start, self.current_token().span().end))
                            .build()
                    })?;

                    let name = if let AnyNode::VariableExpr(var) = arg_node.data.clone() {
                        var.name.clone()
                    } else {
                        return Err(ParseErrorBuilder::new()
                            .message("Expected identifier for keyword argument")
                            .span(arg_node.span.into())
                            .build());
                    };

                    let span = Span::new(
                        arg_node.span.start,
                        self.ast
                            .get_node(value)
                            .map_or_else(|| self.current_token().span().end, |node| node.span.end),
                    );

                    let argument = ArgumentExpr::new(name, value, NodeID::new(0, 0), span);
                    let arg_id = self.alloc_node(
                        NodeKind::Expression,
                        AnyNode::ArgumentExpr(argument),
                        span,
                    );
                    keywords.push(arg_id);
                } else {
                    args.push(arg);
                }
            }
        }

        self.expect(TokenKind::RightParen)?;
        let end = self.current_token().span().end;
        let span = Span::new(start, end);
        let call = CallExpr::new(func, args, keywords, NodeID::new(0, 0), span);
        let node_id = self.alloc_node(NodeKind::Expression, AnyNode::CallExpr(call), span);
        Ok(node_id)
    }

    /// Parse an expression but stop at slice/subscript delimiters (colons, commas, brackets)
    fn parse_expression_until_delimiter(&mut self) -> ParseResult<NodeID> {
        let mut lhs = self.parse_prefix_expr()?;

        loop {
            let op = self.current_token().kind();

            if matches!(op, TokenKind::Colon | TokenKind::Comma | TokenKind::RightBracket) {
                break;
            }

            let Some((_left_bp, right_bp)) = infix_binding_power(*op) else { break };

            lhs = match op {
                TokenKind::LeftParen => self.parse_call_expr_with_lhs(lhs)?,
                TokenKind::LeftBracket => self.parse_subscription_expr_with_lhs(lhs)?,
                TokenKind::Dot => self.parse_attribute_expr_with_lhs(lhs)?,
                TokenKind::If => {
                    if self.context_stack.in_comprehension() {
                        break;
                    }
                    self.parse_ternary_expr(lhs, right_bp)?
                }
                _ => self.parse_binary_expr(lhs, right_bp)?,
            }
        }

        Ok(lhs)
    }

    /// Parse a slice starting from a colon (no start expression)
    #[allow(clippy::similar_names)]
    fn parse_slice_from_colon(&mut self, start_pos: usize) -> ParseResult<NodeID> {
        self.skip();

        let stop = if self.check(TokenKind::Colon) || self.check(TokenKind::RightBracket) {
            None
        } else {
            Some(self.parse_expression_until_delimiter()?)
        };

        let step = if self.check(TokenKind::Colon) {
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
        let slice = SliceExpr::new(None, stop, step, NodeID::new(0, 0), span);
        Ok(self.alloc_node(NodeKind::Expression, AnyNode::SliceExpr(slice), span))
    }

    /// Parse a slice that has a start expression
    #[allow(clippy::similar_names)]
    fn parse_slice_with_start(
        &mut self,
        start_expr: NodeID,
        start_pos: usize,
    ) -> ParseResult<NodeID> {
        self.skip();

        let stop = if self.check(TokenKind::Colon) || self.check(TokenKind::RightBracket) {
            None
        } else {
            Some(self.parse_expression_until_delimiter()?)
        };

        let step = if self.check(TokenKind::Colon) {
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
        let slice = SliceExpr::new(Some(start_expr), stop, step, NodeID::new(0, 0), span);
        Ok(self.alloc_node(NodeKind::Expression, AnyNode::SliceExpr(slice), span))
    }

    /// Parse a subscription expression with a given object expression
    pub(crate) fn parse_subscription_expr_with_lhs(
        &mut self,
        object: NodeID,
    ) -> ParseResult<NodeID> {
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
                let tuple = TupleExpr::new(elements, NodeID::new(0, 0), tuple_span);
                self.alloc_node(NodeKind::Expression, AnyNode::TupleExpr(tuple), tuple_span)
            } else {
                first_expr
            }
        };

        self.expect(TokenKind::RightBracket)?;

        let end = self.current_token().span().end;
        let span = Span::new(start, end);
        let subscription = SubscriptionExpr::new(object, index, NodeID::new(0, 0), span);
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

    /// Parse a yield from expression
    pub(crate) fn parse_yield_from_expr(&mut self, start: usize) -> ParseResult<NodeID> {
        self.skip();
        let expr = self.parse_expression()?;
        let end = self
            .ast
            .get_node(expr)
            .map_or_else(|| self.current_token().span().end, |node| node.span.end);
        let span = Span::new(start, end);
        let yield_from = YieldFromExpr::new(expr, NodeID::new(0, 0), span);
        let node_id =
            self.alloc_node(NodeKind::Expression, AnyNode::YieldFromExpr(yield_from), span);
        Ok(node_id)
    }
}

impl Parse for AwaitExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start = parser.current_token().span().start;
        parser.skip();
        let value = parser.parse_expression()?;
        let end = parser
            .ast
            .get_node(value)
            .map_or_else(|| parser.current_token().span().end, |node| node.span.end);
        let span = Span::new(start, end);
        let await_expr = Self::new(value, NodeID::new(0, 0), span);
        let node_id = parser.alloc_node(NodeKind::Expression, AnyNode::AwaitExpr(await_expr), span);
        Ok(node_id)
    }
}

impl Parse for YieldExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start = parser.current_token().span().start;
        parser.skip();

        if parser.check(TokenKind::From) {
            return parser.parse_yield_from_expr(start);
        }

        let value = if [
            TokenKind::Newline,
            TokenKind::Semicolon,
            TokenKind::RightParen,
            TokenKind::RightBracket,
            TokenKind::RightBrace,
            TokenKind::Colon,
            TokenKind::Comma,
        ]
        .contains(parser.current_token().kind())
        {
            None
        } else {
            Some(parser.parse_expression()?)
        };

        let end = match &value {
            Some(expr_id) => parser
                .ast
                .get_node(*expr_id)
                .map_or_else(|| parser.current_token().span().end, |node| node.span.end),
            None => parser.current_token().span().end,
        };

        let span = Span::new(start, end);
        let yield_expr = Self::new(value, NodeID::new(0, 0), span);
        let node_id = parser.alloc_node(NodeKind::Expression, AnyNode::YieldExpr(yield_expr), span);
        Ok(node_id)
    }
}
