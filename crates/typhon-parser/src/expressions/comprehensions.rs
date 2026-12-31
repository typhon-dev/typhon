//! Comprehension expression parsing
//!
//! This module handles parsing of:
//!
//! - List comprehensions: `[expr for x in iter if cond]`
//! - Set comprehensions: `{expr for x in iter if cond}`
//! - Dict comprehensions: `{k: v for x in iter if cond}`
//! - Generator expressions: `(expr for x in iter if cond)`

use typhon_ast::expressions::{
    ComprehensionFor,
    DictComprehensionExpr,
    GeneratorExpr,
    ListComprehensionExpr,
    SetComprehensionExpr,
};
use typhon_ast::node::{AnyNode, NodeId};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::context::{Context, ContextType};
use crate::diagnostics::ParseResult;
use crate::parser::Parser;

impl Parser<'_> {
    /// A generator passed directly to a call shares its closing parenthesis with the call.
    fn parse_comprehension_expr(
        &mut self,
        start: usize,
        closing_token: TokenKind,
        create_node: impl FnOnce(Vec<ComprehensionFor>) -> AnyNode,
    ) -> ParseResult<NodeId> {
        self.expect(TokenKind::For)?;
        self.context_stack.push(Context::new(
            ContextType::Comprehension,
            None,
            self.context_stack.current_indent_level(),
        ));

        let generators = self.parse_comprehension_generators();

        drop(self.context_stack.pop());

        let generators = generators?;
        let end = self.consume(closing_token)?.span().end;

        Ok(self.alloc_linked_expr(create_node(generators), Span::new(start, end)))
    }

    /// Parse a single comprehension for clause
    ///
    /// Parses: `for target in iterable [if condition]*`
    pub(crate) fn parse_comprehension_for(&mut self) -> ParseResult<ComprehensionFor> {
        // Parse target (stops at 'in' keyword)
        let target = self.parse_for_target()?;

        // Expect 'in'
        self.expect(TokenKind::In)?;

        // Parse iterable (stop at 'if' keyword to avoid parsing ternary expressions)
        let iterable = self.parse_comprehension_condition()?;

        // Parse conditions (if any)
        let mut conditions = vec![];

        while self.expect(TokenKind::If).is_ok() {
            // Use parse_comprehension_condition() to exclude ternary expressions
            conditions.push(self.parse_comprehension_condition()?);
        }

        // Create the generator
        Ok(ComprehensionFor::new(target, iterable, conditions))
    }

    /// Parse comprehension generators (for clauses)
    ///
    /// Parses one or more for clauses in a comprehension
    pub(crate) fn parse_comprehension_generators(&mut self) -> ParseResult<Vec<ComprehensionFor>> {
        let mut generators = vec![];

        // Parse the first generator (required)
        let generator = self.parse_comprehension_for()?;

        generators.push(generator);

        // Parse additional generators (optional)
        while self.expect(TokenKind::For).is_ok() {
            generators.push(self.parse_comprehension_for()?);
        }

        Ok(generators)
    }

    /// Parse a dictionary comprehension expression
    ///
    /// Parses: `{key: value for target in iterable}`
    pub(crate) fn parse_dict_comprehension(
        &mut self,
        key: NodeId,
        value: NodeId,
        start: usize,
    ) -> ParseResult<NodeId> {
        self.parse_comprehension_expr(start, TokenKind::RightBrace, |generators| {
            AnyNode::DictComprehensionExpr(DictComprehensionExpr::new(key, value, generators))
        })
    }

    /// Parse a generator expression
    ///
    /// Parses: `(expr for target in iterable)`
    pub(crate) fn parse_generator_expr(
        &mut self,
        expr: NodeId,
        start: usize,
    ) -> ParseResult<NodeId> {
        self.parse_comprehension_expr(start, TokenKind::RightParen, |generators| {
            AnyNode::GeneratorExpr(GeneratorExpr::new(expr, generators))
        })
    }

    /// Parse a list comprehension expression
    ///
    /// Parses: `[expr for target in iterable]`
    pub(crate) fn parse_list_comprehension(
        &mut self,
        expr: NodeId,
        start: usize,
    ) -> ParseResult<NodeId> {
        self.parse_comprehension_expr(start, TokenKind::RightBracket, |generators| {
            AnyNode::ListComprehensionExpr(ListComprehensionExpr::new(expr, generators))
        })
    }

    /// Parse a set comprehension expression
    ///
    /// Parses: `{expr for target in iterable}`
    pub(crate) fn parse_set_comprehension(
        &mut self,
        expr: NodeId,
        start: usize,
    ) -> ParseResult<NodeId> {
        self.parse_comprehension_expr(start, TokenKind::RightBrace, |generators| {
            AnyNode::SetComprehensionExpr(SetComprehensionExpr::new(expr, generators))
        })
    }
}
