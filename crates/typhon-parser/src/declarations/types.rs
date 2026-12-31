//! Type declaration parsing.

use typhon_ast::declarations::TypeDecl;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::context::{Context, ContextType};
use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for TypeDecl {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Consume the 'type' keyword (which is an identifier)
        parser.skip();

        // Parse the type name (identifier)
        let name = if parser.check(TokenKind::Identifier) {
            parser.ast.intern(parser.current_token().lexeme)
        } else {
            return Err(parser.error("Expected type name"));
        };

        parser.skip(); // Consume the identifier

        // Expect the '=' token
        parser.expect(TokenKind::Assign)?;

        // Push type annotation context
        parser.context_stack.push(Context::new(
            ContextType::TypeAnnotation,
            None,
            parser.context_stack.current_indent_level(),
        ));

        // Parse the original type expression
        let original_type = parser.parse_expression()?;

        // Pop type annotation context
        drop(parser.context_stack.pop());

        // Get the end position
        let end_pos = parser.get_node_span(original_type)?.end;

        // Create the span for the type declaration
        let span = Span::new(start_pos, end_pos);

        // Create the TypeDef node
        let type_def = Self::new(name, original_type);

        // Allocate the node in the AST
        let node_id =
            parser.ast.alloc_node(NodeKind::Declaration, AnyNode::TypeDecl(type_def), span);

        // Set parent-child relationship
        parser.set_parent(original_type, node_id);

        // Expect a newline or semicolon after the statement
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}
