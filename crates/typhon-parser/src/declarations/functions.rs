//! Function declaration parsing.

use std::mem;

use typhon_ast::declarations::{AsyncFunctionDecl, FunctionDecl};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::context::{Context, ContextFlags, ContextType, FunctionModifiers};
use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for FunctionDecl {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Check for async keyword
        let is_async = if parser.check(TokenKind::Async) {
            parser.skip(); // Consume 'async'

            true
        } else {
            false
        };

        // Expect the 'def' keyword
        parser.expect(TokenKind::Def)?;

        // Decorators belong to the declaration, not the function body's fresh scope.
        let decorators = mem::take(&mut parser.context_stack.current_mut().decorator_stack);

        // Create a context for the function declaration
        let function_modifiers = FunctionModifiers { is_async, ..Default::default() };
        let context_flags = ContextFlags { fn_modifiers: function_modifiers, ..Default::default() };

        parser.context_stack.push(
            Context::new(ContextType::Function, None, parser.context_stack.current_indent_level())
                .with_flags(context_flags),
        );

        // Parse the function name (identifier)
        let name = if parser.check(TokenKind::Identifier) {
            parser.ast.intern(parser.current_token().lexeme)
        } else {
            return Err(parser.error("Expected function name"));
        };

        parser.skip(); // Consume the identifier

        // Parse the parameter list
        parser.expect(TokenKind::LeftParen)?;

        let parameters = parser.parse_parameter_list()?;

        parser.expect(TokenKind::RightParen)?;

        // Parse required return type annotation
        if !parser.check(TokenKind::Arrow) {
            return Err(parser.error("Expected return type annotation"));
        }

        parser.expect(TokenKind::Arrow)?; // Consume '->'

        let return_type = parser.parse_expression()?;

        // Parse the function body
        let body = parser.parse_block()?;

        // Get the end position
        let end_pos = if body.is_empty() {
            // If no body, use the end of the function signature
            parser.get_node_span(return_type)?.end
        } else {
            // Use the end of the last statement in the body
            let last_stmt = body.last().unwrap();

            parser.get_node_span(*last_stmt)?.end
        };

        // Create the span for the function declaration
        let span = Span::new(start_pos, end_pos);

        // Create the appropriate function node based on the async flag
        let node_id = if is_async {
            // Create an AsyncFunctionDef node for async functions
            let mut async_function_def =
                AsyncFunctionDecl::new(name, parameters.clone(), body.clone())
                    .with_return_type(return_type);

            // Apply decorators if any
            if !decorators.is_empty() {
                async_function_def = async_function_def.with_decorators(decorators.clone());
            }

            // Allocate the node in the AST
            parser.ast.alloc_node(
                NodeKind::Declaration,
                AnyNode::AsyncFunctionDecl(async_function_def),
                span,
            )
        } else {
            // Create a regular FunctionDef node for non-async functions
            let mut function_def =
                Self::new(name, parameters.clone(), body.clone()).with_return_type(return_type);

            // Apply decorators if any
            if !decorators.is_empty() {
                function_def = function_def.with_decorators(decorators.clone());
            }

            // Allocate the node in the AST
            parser.ast.alloc_node(NodeKind::Declaration, AnyNode::FunctionDecl(function_def), span)
        };

        // Set parent-child relationships
        for param in &parameters {
            parser.set_parent(*param, node_id);
        }

        parser.set_parent(return_type, node_id);

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        // Set parent relationship for decorators
        for decorator in &decorators {
            parser.set_parent(*decorator, node_id);
        }

        // Pop the function context
        drop(parser.context_stack.pop());

        Ok(node_id)
    }
}
