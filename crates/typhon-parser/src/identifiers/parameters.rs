//! Parameter identifier parsing for the Typhon programming language.

use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;

use crate::context::{Context, ContextType};
use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for ParameterIdent {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Parse the parameter name
        // Accept both Identifier and Underscore tokens (e.g. `lambda v, _: ...`)
        if !parser.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
            return Err(parser.error("Expected parameter name"));
        }

        let token = parser.current.clone();
        let name = parser.ast.intern(token.lexeme);
        let span = Parser::token_to_span(&token);

        // Consume the parameter name
        parser.skip();

        // Create the parameter node
        let mut parameter = Self::new(name);

        // Check for type annotation
        if parser.check(TokenKind::Colon) {
            parser.skip(); // Skip the colon

            // Push type annotation context
            parser.context_stack.push(Context::new(
                ContextType::TypeAnnotation,
                None,
                parser.context_stack.current_indent_level(),
            ));

            // Parse the type expression
            let type_annotation = parser.parse_type_expression()?;

            parameter.type_annotation = Some(type_annotation);

            // Pop type annotation context
            drop(parser.context_stack.pop());
        }

        // Check for default value
        if parser.check(TokenKind::Assign) {
            parser.skip(); // Skip the equals sign

            // Set the in_default_arg flag
            let old_default = parser.context_stack.current_mut().flags.in_default_arg;

            parser.context_stack.current_mut().flags.in_default_arg = true;

            // Parse the default value
            let default_value = parser.parse_expression()?;

            parameter.default_value = Some(default_value);

            // Restore the flag
            parser.context_stack.current_mut().flags.in_default_arg = old_default;
        }

        // Allocate the node in the AST
        let node_id =
            parser.ast.alloc_node(NodeKind::Identifier, AnyNode::ParameterIdent(parameter), span);

        Ok(node_id)
    }
}
