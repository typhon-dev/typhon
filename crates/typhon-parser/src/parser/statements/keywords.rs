//! Builtin keyword statement parsing (`assert`, `del`, `global`, `nonlocal`, `pass`, `expression_stmt`, `variable_decl`).
//!
//! This module contains parsers for Python's core statement keywords that match
//! the statement types defined in `typhon_ast::nodes::statements_core`.

use typhon_ast::nodes::{
    AnyNode,
    AssertStmt,
    DeleteStmt,
    ExpressionStmt,
    GlobalStmt,
    NodeID,
    NodeKind,
    NonlocalStmt,
    PassStmt,
    VariableExpr,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for AssertStmt {
    /// Parse an assert statement (e.g. `assert condition [, message]`).
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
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
        let assert = Self::new(condition, message, NodeID::placeholder(), span);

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
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Consume the 'del' token
        parser.skip();

        // Parse one or more targets
        let mut targets = Vec::new();

        loop {
            // Parse the target expression
            let target = parser.parse_expression()?;
            targets.push(target);

            // Check if there are more targets
            if parser.check(TokenKind::Comma) {
                parser.skip(); // consume ','
                continue;
            }

            break;
        }

        // Get the end position
        let end_pos = if targets.is_empty() {
            // Fallback to current token position
            parser.current_token().span.start
        } else {
            let last_target = targets.last().unwrap();

            parser.get_node_span(*last_target)?.end
        };

        // Create a span
        let span = Span::new(start_pos, end_pos);

        // Create a DeleteStmt node
        let delete = Self::new(targets.clone(), NodeID::placeholder(), span);

        // Allocate the node in the AST
        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::DeleteStmt(delete), span);

        // Set parent-child relationships
        for target in &targets {
            parser.set_parent(*target, node_id);
        }

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for ExpressionStmt {
    /// Parse an expression statement.
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Parse the expression
        let expression = parser.parse_expression()?;

        // Get the end position
        let end_pos = parser.get_node_span(expression)?.end;

        // Create a span
        let span = Span::new(start_pos, end_pos);

        // Create an ExpressionStmt node
        let expr_stmt = Self::new(expression, NodeID::placeholder(), span);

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
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Consume the 'global' token
        parser.skip();

        // Parse one or more names
        let mut variable_ids = Vec::new();

        loop {
            // Parse the name as an identifier
            if parser.check(TokenKind::Identifier) {
                let name_token = parser.current_token();
                let name = name_token.lexeme.to_string();
                let var_span = parser.token_to_span(name_token);

                // Create a Variable node for each name
                let variable = VariableExpr::new(name, NodeID::placeholder(), var_span);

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
        let global = Self::new(variable_ids, NodeID::placeholder(), span);

        // Allocate the node in the AST
        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::GlobalStmt(global), span);

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for NonlocalStmt {
    /// Parse a nonlocal statement (e.g. `nonlocal x, y, z`).
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Consume the 'nonlocal' token
        parser.skip();

        // Parse one or more names
        let mut variable_ids = Vec::new();

        loop {
            // Parse the name as an identifier
            if parser.check(TokenKind::Identifier) {
                let name_token = parser.current_token();
                let name = name_token.lexeme.to_string();
                let var_span = parser.token_to_span(name_token);

                // Create a Variable node for each name
                let variable = VariableExpr::new(name, NodeID::placeholder(), var_span);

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
        let nonlocal = Self::new(variable_ids, NodeID::placeholder(), span);

        // Allocate the node in the AST
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::NonlocalStmt(nonlocal), span);

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for PassStmt {
    /// Parse a pass statement (e.g. `pass`).
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        // Get the span of the 'pass' token
        let token = parser.current_token().clone();
        let span = parser.token_to_span(&token);

        // Consume the 'pass' token
        parser.skip();

        // Create the Pass node
        let pass = Self::new(NodeID::placeholder(), span);

        // Allocate the node in the AST
        let node_id = parser.ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(pass), span);

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}
