//! Core expression parsing logic using Pratt parsing
//!
//! This module contains the main Pratt parser implementation for handling
//! operator precedence and associativity correctly.

use typhon_ast::expressions::{
    AwaitExpr,
    FmtStringExpr,
    LambdaExpr,
    LiteralExpr,
    StarredExpr,
    TemplateStringExpr,
    VariableExpr,
    YieldExpr,
};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use super::operators;
use crate::context::{Context, ContextType};
use crate::diagnostics::{ParseErrorBuilder, ParseResult};
use crate::parser::{Parse, Parser};
impl Parse for LambdaExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start = parser.current_token().span().start;

        parser.expect(TokenKind::Lambda)?;

        let mut parameters = vec![];

        while !parser.check(TokenKind::Colon) {
            let parameter = parser.parse_lambda_parameter()?;

            parameters.push(parameter);

            if !parser.check(TokenKind::Comma) {
                break;
            }

            parser.skip();

            if parser.check(TokenKind::Colon) {
                break;
            }
        }

        parser.expect(TokenKind::Colon)?;

        let body = parser.parse_expression()?;
        let end = parser
            .ast
            .get_node(body)
            .map_or_else(|| parser.current_token().span().end, |node| node.span.end);
        let span = Span::new(start, end);
        let lambda = Self::new(parameters, body);
        let node_id = parser.alloc_node(NodeKind::Expression, AnyNode::LambdaExpr(lambda), span);

        Ok(node_id)
    }
}

impl Parser<'_> {
    /// Parse a single atom, before any call, attribute or subscript trailers.
    fn parse_atom(&mut self) -> ParseResult<NodeId> {
        match self.current_token().kind() {
            // Literals
            TokenKind::IntLiteral
            | TokenKind::FloatLiteral
            | TokenKind::StringLiteral
            | TokenKind::RawStringLiteral
            | TokenKind::MultilineStringLiteral
            | TokenKind::BytesLiteral
            | TokenKind::MultilineBytesLiteral
            | TokenKind::True
            | TokenKind::False
            | TokenKind::None
            | TokenKind::Ellipsis => self.parse::<LiteralExpr>(),

            // Identifiers
            TokenKind::Identifier => self.parse::<VariableExpr>(),

            // Soft keywords that can be used as identifiers in expressions
            TokenKind::Type | TokenKind::Match | TokenKind::Case => {
                self.parse_soft_keyword_as_identifier()
            }

            // Grouping/tuples
            TokenKind::LeftParen => {
                let start = self.current_token().span().start;

                self.skip(); // Consume '('

                // Check for empty parentheses ()
                if self.check(TokenKind::RightParen) {
                    self.skip(); // Consume ')'

                    // Empty tuple
                    return Ok(self.create_tuple_literal(vec![]));
                }

                // Parse the first expression
                let expr = self.parse_expression_bp(0)?;

                // Check if it's a generator expression
                if self.check(TokenKind::For) {
                    return self.parse_generator_expr(expr, start);
                }

                // Check for a tuple by looking for comma
                if self.check(TokenKind::Comma) {
                    return self.parse_tuple_literal(expr);
                }

                let end = self.current_token().span().end;

                self.expect(TokenKind::RightParen)?;

                // Create a grouping expression to preserve the parentheses in the AST
                Ok(self.create_grouping_expr(expr, start, end))
            }

            // Lists
            TokenKind::LeftBracket => self.parse_list_or_list_comprehension(),

            // Dicts and sets
            TokenKind::LeftBrace => self.parse_set_or_dict_literal(),

            TokenKind::Error => Err(self.invalid_token_error()),

            // F-strings and template strings
            TokenKind::FmtStringLiteral | TokenKind::MultilineFmtStringLiteral => {
                self.parse::<FmtStringExpr>()
            }
            TokenKind::TmplStringLiteral | TokenKind::MultilineTmplStringLiteral => {
                self.parse::<TemplateStringExpr>()
            }

            _ => Err(ParseErrorBuilder::new()
                .message(format!(
                    "Unexpected token in expression: {:?}",
                    self.current_token().kind()
                ))
                .span(self.create_source_span(
                    self.current_token().span().start,
                    self.current_token().span().end,
                ))
                .build()),
        }
    }

    /// Parse up through `or`, leaving the next comprehension `if` for its clause.
    pub(crate) fn parse_comprehension_condition(&mut self) -> ParseResult<NodeId> {
        self.parse_expression_bp(operators::OR_BP)
    }

    /// Parse an expression.
    ///
    /// This is the main entry point for expression parsing. It delegates to the
    /// Pratt parser (`parse_expression_bp`) with minimum
    /// binding power of 0, allowing all operators to be parsed with correct precedence.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// expression: prefix_expr (infix_op expression)*
    /// prefix_expr: literal | identifier | unary_op expression | "(" expression ")"
    ///            | "[" expression "]" | "{" expression "}" | lambda | await | yield
    /// infix_op: binary_op | "(" | "[" | "." | "if"
    /// binary_op: "+" | "-" | "*" | "/" | "%" | "**" | "==" | "!=" | "<" | ">"
    ///          | "<=" | ">=" | "and" | "or" | "in" | "is" | ...
    /// ```
    ///
    /// ## Examples
    ///
    /// Simple literals:
    ///
    /// ```python
    /// 42
    /// "hello"
    /// True
    /// ```
    ///
    /// Binary operations:
    ///
    /// ```python
    /// x + y
    /// a * b + c
    /// count >= 10 and active
    /// ```
    ///
    /// Ternary conditional:
    ///
    /// ```python
    /// value if condition else default
    /// x if x > 0 else 0
    /// ```
    ///
    /// Function calls and attribute access:
    ///
    /// ```python
    /// func(arg1, arg2)
    /// obj.method()
    /// data[index]
    /// ```
    ///
    /// Complex expressions:
    ///
    /// ```python
    /// (x + y) * z
    /// [item for item in items if item.active]
    /// lambda x: x * 2
    /// await get_data()
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - Prefix expression parsing fails (invalid token, malformed literal, etc.)
    /// - Binary operator's right-hand side fails to parse
    /// - Ternary operator missing `else` keyword or has malformed condition/values
    /// - Postfix operators (call, subscript, attribute) fail to parse their arguments
    /// - Unexpected token encountered in expression context
    pub fn parse_expression(&mut self) -> ParseResult<NodeId> {
        // Use the Pratt parser with minimum binding power of 0
        // This handles all operators with correct precedence and associativity
        self.parse_expression_bp(0)
    }

    /// Parse an expression with Pratt parsing (operator precedence)
    ///
    /// This is the core of the expression parser. It uses binding power
    /// to correctly handle operator precedence and associativity.
    ///
    /// ## Parameters
    ///
    /// - `min_bp`: Minimum binding power - operators with lower binding power will stop parsing
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - Prefix expression parsing fails (invalid token, malformed literal, etc.)
    /// - Binary operator's right-hand side fails to parse
    /// - Ternary operator missing 'else' keyword or malformed condition/values
    /// - Postfix operators (call, subscript, attribute) fail to parse their arguments
    pub(super) fn parse_expression_bp(&mut self, min_bp: u8) -> ParseResult<NodeId> {
        if min_bp > operators::COMPARISON_BP && self.check(TokenKind::Not) {
            return Err(self.error("Parenthesize 'not' in this operand"));
        }

        let lhs = self.parse_prefix_expr()?;

        self.parse_expression_tail(lhs, min_bp)
    }

    /// Each Pratt frame owns its comparison. Parentheses and logical operands start new frames.
    fn parse_expression_tail(&mut self, mut lhs: NodeId, min_bp: u8) -> ParseResult<NodeId> {
        let mut saw_comparison = false;

        // Loop while current token is an infix/postfix operator with sufficient binding power
        loop {
            let op = self.current_token().kind();

            // If we're in a ForTarget context, stop at 'in' keyword
            if self.context_stack.in_for_target() && *op == TokenKind::In {
                break;
            }

            // Get operator binding power - returns None if not an infix operator
            let Some((left_bp, right_bp)) = operators::infix_binding_power(*op) else {
                break;
            };

            // If left binding power < min_bp, this operator binds too weakly
            if left_bp < min_bp {
                break;
            }

            let is_comparison = left_bp == operators::COMPARISON_BP;

            if is_comparison && saw_comparison {
                return Err(self.error("Chained comparisons are not supported yet"));
            }

            saw_comparison |= is_comparison;

            // Handle the infix operator based on its type
            lhs = match op {
                // Postfix: function call
                TokenKind::LeftParen => self.parse_call_expr_with_lhs(lhs)?,
                // Postfix: subscript
                TokenKind::LeftBracket => self.parse_subscription_expr_with_lhs(lhs)?,
                // Postfix: attribute access
                TokenKind::Dot => self.parse_attribute_expr_with_lhs(lhs)?,
                // Ternary: value if condition else other_value
                TokenKind::If if self.context_stack.in_comprehension() => break,
                TokenKind::If => self.parse_ternary_expr(lhs, right_bp)?,
                // Binary operators
                _ => self.parse_binary_expr(lhs, right_bp)?,
            }
        }

        Ok(lhs)
    }

    /// Parse an expression for use as a for-loop target (excludes `in` operator)
    ///
    /// This is used in for-loop statements where we need to parse the target variable(s)
    /// but stop before consuming the `in` keyword. For example, in `for i in range(10):`,
    /// this parses just `i` and leaves `in` for the for-statement parser to consume.
    ///
    /// Supports tuple unpacking: `for k, v in dict.items():`
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if the target expression is invalid.
    pub(crate) fn parse_for_target(&mut self) -> ParseResult<NodeId> {
        // Push ForTarget context to help nested parsing functions know we're in a for-target
        self.context_stack.push(Context::new(ContextType::ForTarget, None, 0));

        let target = self.parse_prefix_expr().and_then(|lhs| {
            if self.check(TokenKind::Comma) {
                self.parse_tuple_literal(lhs)
            } else {
                self.parse_expression_tail(lhs, 0)
            }
        });

        drop(self.context_stack.pop());

        target
    }

    /// Parse an unannotated lambda parameter without consuming the body colon.
    fn parse_lambda_parameter(&mut self) -> ParseResult<NodeId> {
        if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
            return Err(self.error("Expected parameter name"));
        }

        let token = self.current_token().clone();
        let name = self.ast.intern(token.lexeme);
        let span = Self::token_to_span(&token);
        let mut parameter = ParameterIdent::new(name);

        self.skip();

        if self.check(TokenKind::Assign) {
            self.skip();

            let old_default = self.context_stack.current_mut().flags.in_default_arg;

            self.context_stack.current_mut().flags.in_default_arg = true;

            let default_value = self.parse_expression();

            self.context_stack.current_mut().flags.in_default_arg = old_default;
            parameter = parameter.with_default(default_value?);
        }

        Ok(self.alloc_node(NodeKind::Identifier, AnyNode::ParameterIdent(parameter), span))
    }

    fn parse_prefix_expr(&mut self) -> ParseResult<NodeId> {
        match self.current_token().kind() {
            TokenKind::Plus | TokenKind::Minus | TokenKind::Tilde => self.parse_unary_arithmetic(),
            TokenKind::Not => self.parse_unary_not(),
            TokenKind::Lambda => self.parse::<LambdaExpr>(),
            TokenKind::Await => self.parse::<AwaitExpr>(),
            TokenKind::Yield => self.parse::<YieldExpr>(),
            TokenKind::Star => self.parse_starred_expr(false),
            TokenKind::DoubleStar => self.parse_starred_expr(true),
            _ => self.parse_atom(),
        }
    }

    /// An awaited primary includes trailers, but not a following power or binary operator.
    pub(super) fn parse_primary(&mut self) -> ParseResult<NodeId> {
        let atom = self.parse_atom()?;

        self.parse_expression_tail(atom, operators::POSTFIX_BP)
    }

    /// Parse a starred expression.
    pub(crate) fn parse_starred_expr(&mut self, is_double_star: bool) -> ParseResult<NodeId> {
        let start = self.current_token().span().start;

        if is_double_star {
            self.expect(TokenKind::DoubleStar)?;
        } else {
            self.expect(TokenKind::Star)?;
        }

        let value = self.parse_expression()?;
        let end = self
            .ast
            .get_node(value)
            .map_or_else(|| self.current_token().span().end, |node| node.span.end);
        let span = Span::new(start, end);
        let starred = StarredExpr::new(value);
        let node_id = self.alloc_node(NodeKind::Expression, AnyNode::StarredExpr(starred), span);

        Ok(node_id)
    }
}
