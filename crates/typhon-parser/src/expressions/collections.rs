//! Container expression parsing (lists, dicts, sets, tuples)

use typhon_ast::node::{AnyNode, NodeId};
use typhon_lexer::token::TokenKind;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::Parser;

impl Parser<'_> {
    /// A star can introduce a set element, but not either side of a key-value pair.
    fn check_dict_operand(&self, operand: NodeId) -> ParseResult<()> {
        let id = self.ast.ungrouped(operand);

        if let Some(node) = self.ast.get_node(id)
            && matches!(node.data, AnyNode::StarredExpr(_))
        {
            return Err(ParseError::invalid_syntax(
                "A dictionary key or value cannot be starred",
                self.create_source_span(node.span.start, node.span.start + 1),
            ));
        }

        Ok(())
    }

    fn parse_dict_entry(&mut self, key: NodeId) -> ParseResult<(NodeId, NodeId)> {
        self.check_dict_operand(key)?;
        self.expect(TokenKind::Colon)?;

        let value = self.parse_expression()?;

        self.check_dict_operand(value)?;

        Ok((key, value))
    }

    /// Finish dictionary entries after the first key has been parsed.
    fn parse_dict_literal_entries(
        &mut self,
        first_expr: NodeId,
        start: usize,
    ) -> ParseResult<NodeId> {
        let first = self.parse_dict_entry(first_expr)?;

        if self.check(TokenKind::For) {
            return self.parse_dict_comprehension(first.0, first.1, start);
        }

        let mut entries = vec![first];

        while self.check(TokenKind::Comma) {
            self.skip();

            if self.check(TokenKind::RightBrace) {
                break;
            }

            let key = self.parse_expression()?;

            entries.push(self.parse_dict_entry(key)?);
        }

        let end = self.consume(TokenKind::RightBrace)?.span.end;

        Ok(self.create_dict_literal(entries, start, end))
    }

    /// Parse a list or list comprehension expression
    pub(crate) fn parse_list_or_list_comprehension(&mut self) -> ParseResult<NodeId> {
        // Consume '['
        let bracket = self.consume(TokenKind::LeftBracket)?;

        // Check if it's an empty list
        if self.expect(TokenKind::RightBracket).is_ok() {
            // Create an empty list
            return Ok(self.create_list_literal(
                vec![],
                bracket.span().start,
                self.current_token().span().end,
            ));
        }

        // Not empty, parse the first element
        let first_expr = self.parse_expression()?;

        // Check if it's a list comprehension
        if self.check(TokenKind::For) {
            // It's a list comprehension
            return self.parse_list_comprehension(first_expr, bracket.span().start);
        }

        // Create the list with the first element
        let mut elements = vec![];

        elements.push(first_expr);

        // Parse additional elements
        while self.expect(TokenKind::Comma).is_ok() {
            // Check if we're at the end (trailing comma)
            if self.check(TokenKind::RightBracket) {
                break;
            }

            // Parse the next element
            elements.push(self.parse_expression()?);
        }

        // Expect ']'
        let closing_bracket = self.consume(TokenKind::RightBracket)?;

        // Create the list literal
        Ok(self.create_list_literal(elements, bracket.span().start, closing_bracket.span().end))
    }

    /// Finish set elements after the first element has been parsed.
    fn parse_set_literal_elements(
        &mut self,
        first_expr: NodeId,
        start: usize,
    ) -> ParseResult<NodeId> {
        // It's a set
        // Check for comprehension
        if self.check(TokenKind::For) {
            // It's a set comprehension
            return self.parse_set_comprehension(first_expr, start);
        }

        // Create the set with the first element
        let mut elements = vec![];

        elements.push(first_expr);

        // Parse additional elements
        while self.check(TokenKind::Comma) {
            self.skip(); // Consume ','

            // Check if we're at the end (trailing comma)
            if self.check(TokenKind::RightBrace) {
                break;
            }

            // Parse the next element
            let element = self.parse_expression()?;

            elements.push(element);
        }

        // Expect '}'
        self.expect(TokenKind::RightBrace)?;

        let end = self.current_token().span().end;

        // Create the set literal
        Ok(self.create_set_literal(elements, start, end))
    }

    /// Parse a set or dictionary literal
    pub(crate) fn parse_set_or_dict_literal(&mut self) -> ParseResult<NodeId> {
        // Empty dictionary or set
        let start = self.current_token().span().start;

        self.skip(); // Consume '{'

        // Check if it's an empty dictionary or set
        if self.check(TokenKind::RightBrace) {
            self.skip(); // Consume '}'

            let end = self.current_token().span().end;

            // Determine if it's an empty set or an empty dictionary
            // Empty dictionaries are more common, so we'll default to that
            return Ok(self.create_dict_literal(vec![], start, end));
        }

        if self.check(TokenKind::DoubleStar) {
            return Err(self.error("Dictionary unpacking ('**') is not supported yet"));
        }

        // Not empty, parse the first key-value pair or set element
        let first_expr = self.parse_comprehension_condition()?;

        // Check if it's a dictionary or a set
        if self.check(TokenKind::Colon) {
            return self.parse_dict_literal_entries(first_expr, start);
        }

        self.parse_set_literal_elements(first_expr, start)
    }

    /// Parse a tuple literal after the first element has already been parsed.
    pub(crate) fn parse_tuple_literal(&mut self, first_element: NodeId) -> ParseResult<NodeId> {
        let mut elements = vec![first_element];

        while self.check(TokenKind::Comma) {
            self.skip();

            if self.check(TokenKind::RightParen) || self.check(TokenKind::In) {
                break;
            }

            let element = self.parse_expression()?;

            elements.push(element);
        }

        if self.check(TokenKind::RightParen) {
            self.skip();
        }

        let tuple = self.create_tuple_literal(elements);

        Ok(tuple)
    }
}
