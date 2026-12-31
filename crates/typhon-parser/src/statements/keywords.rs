//! Builtin keyword statement parsing (`assert`, `del`, `global`, `nonlocal`, `pass`,
//! `expression_stmt`, `variable_decl`).
//!
//! This module contains parsers for Python's core statement keywords that match
//! the statement types defined in `typhon_ast::statements::statements_core`.

use typhon_ast::expressions::VariableExpr;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::{
    AssertStmt,
    DeleteStmt,
    ExpressionStmt,
    GlobalStmt,
    NonlocalStmt,
    PassStmt,
};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};
impl Parse for AssertStmt {
    /// Parse an assert statement (e.g. `assert condition [, message]`).
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Consume the 'assert' token
        parser.skip();

        // Parse the condition expression
        let condition = parser.parse_expression()?;

        // Check for an optional message (after a comma)
        let message = if parser.check(TokenKind::Comma) {
            parser.skip();

            Some(parser.parse_expression()?)
        } else {
            None
        };

        // Get the end position
        let end_pos = match message {
            Some(_) | None => parser.get_node_span(condition)?.end,
        };

        // Create a span
        let span = Span::new(start_pos, end_pos);

        // Create an Assert node
        let assert = Self::new(condition, message);

        // Allocate the node in the AST
        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::AssertStmt(assert), span);

        // Set parent-child relationship
        parser.set_parent(condition, node_id);

        if let Some(msg) = message {
            parser.set_parent(msg, node_id);
        }

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for DeleteStmt {
    /// Parse a delete statement (e.g. `del target`).
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start = parser.consume(TokenKind::Del)?.span.start;
        let mut targets = vec![];
        let end = loop {
            let target = parser.parse_expression()?;

            parser.validate_delete_target(target)?;
            targets.push(target);

            if !parser.check(TokenKind::Comma) {
                break parser.get_node_span(target)?.end;
            }

            let comma = parser.consume(TokenKind::Comma)?;

            if parser.matches(&[
                TokenKind::Newline,
                TokenKind::Semicolon,
                TokenKind::Dedent,
                TokenKind::EndOfFile,
            ]) {
                break comma.span.end;
            }
        };

        parser.expect_statement_end()?;

        let delete = Self::new(targets.clone());
        let id = parser.alloc_node(
            NodeKind::Statement,
            AnyNode::DeleteStmt(delete),
            Span::new(start, end),
        );

        for target in targets {
            parser.set_parent(target, id);
        }

        Ok(id)
    }
}

impl Parse for ExpressionStmt {
    /// Parse an expression statement.
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Parse the expression
        let expression = parser.parse_expression()?;

        // Get the end position
        let end_pos = parser.get_node_span(expression)?.end;

        // Create a span
        let span = Span::new(start_pos, end_pos);

        // Create an ExpressionStmt node
        let expr_stmt = Self::new(expression);

        // Allocate the node in the AST
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::ExpressionStmt(expr_stmt), span);

        // Set parent-child relationship
        parser.set_parent(expression, node_id);

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for GlobalStmt {
    /// Parse a global statement (e.g. `global x, y, z`).
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Consume the 'global' token
        parser.skip();

        // Parse one or more names
        let mut variable_ids = vec![];

        loop {
            // Parse the name as an identifier
            if parser.check(TokenKind::Identifier) {
                let name_token = parser.current_token().clone();
                let name = parser.ast.intern(name_token.lexeme);
                let var_span = Parser::token_to_span(&name_token);

                // Create a Variable node for each name
                let variable = VariableExpr::new(name);

                // Add the variable node to the AST
                let var_node_id = parser.ast.alloc_node(
                    NodeKind::Expression,
                    AnyNode::VariableExpr(variable),
                    var_span,
                );

                // Add the variable node ID to our list
                variable_ids.push(var_node_id);

                parser.skip();
            } else {
                let token = parser.current_token();
                let span: Span = token.span.clone().into();

                return Err(ParseError::unexpected_token(
                    token.kind,
                    vec![TokenKind::Identifier],
                    span.into(),
                ));
            }

            // Check if there are more names
            if parser.check(TokenKind::Comma) {
                parser.skip(); // consume ','

                continue;
            }

            break;
        }

        // Get the end position - use the last token position as end
        let end_pos = parser.current_token().span.start;

        // Create a span
        let span = Span::new(start_pos, end_pos);

        // Create the global statement
        let global = Self::new(variable_ids);

        // Allocate the node in the AST
        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::GlobalStmt(global), span);

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for NonlocalStmt {
    /// Parse a nonlocal statement (e.g. `nonlocal x, y, z`).
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Consume the 'nonlocal' token
        parser.skip();

        // Parse one or more names
        let mut variable_ids = vec![];

        loop {
            // Parse the name as an identifier
            if parser.check(TokenKind::Identifier) {
                let name_token = parser.current_token().clone();
                let name = parser.ast.intern(name_token.lexeme);
                let var_span = Parser::token_to_span(&name_token);

                // Create a Variable node for each name
                let variable = VariableExpr::new(name);

                // Add the variable node to the AST
                let var_node_id = parser.ast.alloc_node(
                    NodeKind::Expression,
                    AnyNode::VariableExpr(variable),
                    var_span,
                );

                // Add the variable node ID to our list
                variable_ids.push(var_node_id);

                parser.skip();
            } else {
                let token = parser.current_token();
                let span: Span = token.span.clone().into();

                return Err(ParseError::unexpected_token(
                    token.kind,
                    vec![TokenKind::Identifier],
                    span.into(),
                ));
            }

            // Check if there are more names
            if parser.check(TokenKind::Comma) {
                parser.skip(); // consume ','

                continue;
            }

            break;
        }

        // Get the end position
        let end_pos = if variable_ids.is_empty() {
            // Fallback to current token position
            parser.current_token().span.start
        } else {
            let last_var = variable_ids.last().unwrap();

            parser.get_node_span(*last_var)?.end
        };

        // Create a span
        let span = Span::new(start_pos, end_pos);

        // Create the NonlocalStmt with the variable IDs
        let nonlocal = Self::new(variable_ids);

        // Allocate the node in the AST
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::NonlocalStmt(nonlocal), span);

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parser<'_> {
    /// Only the final target must be deletable. A receiver such as `f()` in `del f().x` is a value.
    fn validate_delete_target(&self, target: NodeId) -> ParseResult<()> {
        let node =
            self.ast.get_node(target).ok_or_else(|| self.error("Expected a delete target"))?;
        let elements = match &node.data {
            AnyNode::VariableExpr(_) | AnyNode::AttributeExpr(_) | AnyNode::SubscriptionExpr(_) => {
                return Ok(());
            }
            AnyNode::GroupingExpr(group) => return self.validate_delete_target(group.expression),
            AnyNode::ListExpr(list) => &list.elements,
            AnyNode::TupleExpr(tuple) => &tuple.elements,
            _ => {
                return Err(ParseError::invalid_syntax(
                    "Cannot delete this expression",
                    self.create_source_span(node.span.start, node.span.end),
                ));
            }
        };

        for &element in elements {
            self.validate_delete_target(element)?;
        }

        Ok(())
    }
}

impl Parse for PassStmt {
    /// Parse a pass statement (e.g. `pass`).
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Get the span of the 'pass' token
        let token = parser.current_token().clone();
        let span = Parser::token_to_span(&token);

        // Consume the 'pass' token
        parser.skip();

        // Create the Pass node
        let pass = Self::new();

        // Allocate the node in the AST
        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(pass), span);

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}
