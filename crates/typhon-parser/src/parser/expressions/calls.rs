//! Call expression parsing.

use typhon_ast::nodes::{AnyNode, ArgumentExpr, CallExpr, NodeID, NodeKind};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseErrorBuilder, ParseResult};
use crate::parser::Parser;

impl Parser<'_> {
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
                        var.name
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

                let argument = ArgumentExpr::new(name, value);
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
                        var.name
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

                    let argument = ArgumentExpr::new(name, value);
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
        let call = CallExpr::new(func, args, keywords);
        let node_id = self.alloc_node(NodeKind::Expression, AnyNode::CallExpr(call), span);
        Ok(node_id)
    }
}
