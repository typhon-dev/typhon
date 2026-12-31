//! Call expression parsing.

use typhon_ast::expressions::{ArgumentExpr, CallExpr};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::Parser;

impl Parser<'_> {
    /// Keep sequence unpacking in `args` and mapping unpacking in `keywords`.
    pub(super) fn parse_call_expr_with_lhs(&mut self, func: NodeId) -> ParseResult<NodeId> {
        let start = self.get_node_span(func)?.start;
        let opening = self.consume(TokenKind::LeftParen)?;
        let mut args = vec![];
        let mut keywords = vec![];
        let mut saw_mapping = false;
        let end = loop {
            match self.current_token().kind {
                TokenKind::RightParen => break self.consume(TokenKind::RightParen)?.span().end,
                TokenKind::DoubleStar => {
                    keywords.push(self.parse_starred_expr(TokenKind::DoubleStar)?);
                    saw_mapping = true;
                }
                TokenKind::Identifier
                | TokenKind::Underscore
                | TokenKind::Type
                | TokenKind::Match
                | TokenKind::Case
                    if self.peek_token().kind == TokenKind::Assign =>
                {
                    keywords.push(self.parse_keyword_argument()?);
                }
                TokenKind::Star if saw_mapping => {
                    return Err(self.error("Iterable unpacking cannot follow keyword unpacking"));
                }
                TokenKind::Star => args.push(self.parse_starred_expr(TokenKind::Star)?),
                _ if !keywords.is_empty() => {
                    return Err(self.error("Positional argument cannot follow a keyword argument"));
                }
                _ => args.push(self.parse_expression()?),
            }

            if self.check(TokenKind::For) && args.len() == 1 && keywords.is_empty() {
                // The generator consumes the call's closing parenthesis.
                args[0] = self.parse_generator_expr(args[0], opening.span().start)?;

                break self.get_node_span(args[0])?.end;
            }

            if !self.check(TokenKind::Comma) {
                break self.consume(TokenKind::RightParen)?.span().end;
            }

            self.skip();
        };
        let call = CallExpr::new(func, args, keywords);

        Ok(self.alloc_linked_expr(AnyNode::CallExpr(call), Span::new(start, end)))
    }

    /// Read the keyword directly, without allocating an unreachable variable expression.
    fn parse_keyword_argument(&mut self) -> ParseResult<NodeId> {
        let start = self.current_token().span().start;
        let name = self.ast.intern(self.current_token().lexeme());

        self.skip();
        self.expect(TokenKind::Assign)?;

        if self.check(TokenKind::Star) {
            return Err(self.error("Cannot unpack a keyword argument value"));
        }

        let value = self.parse_expression()?;
        let span = Span::new(start, self.get_node_span(value)?.end);
        let argument = ArgumentExpr::new(name, value);
        let id = self.alloc_node(NodeKind::Expression, AnyNode::ArgumentExpr(argument), span);

        self.set_parent(value, id);

        Ok(id)
    }
}
