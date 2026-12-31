//! Class declaration parsing.

use std::mem;

use typhon_ast::declarations::ClassDecl;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::context::{Context, ContextType};
use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for ClassDecl {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        // Get the start position
        let start_pos = parser.current_token().span.start;

        // Expect the 'class' keyword
        parser.expect(TokenKind::Class)?;

        // Create a context for the class declaration
        parser.context_stack.push(Context::new(
            ContextType::Class,
            None,
            parser.context_stack.current_indent_level(),
        ));

        // Parse the class name (identifier)
        let name = if parser.check(TokenKind::Identifier) {
            parser.ast.intern(parser.current_token().lexeme)
        } else {
            return Err(parser.error("Expected class name"));
        };

        parser.skip(); // Consume the identifier

        // Parse optional base classes
        let bases = if parser.check(TokenKind::LeftParen) {
            parser.skip(); // Consume '('

            parser.parse_base_classes()?
        } else {
            vec![]
        };

        // Parse the class body
        let body = parser.parse_block()?;

        // Get the end position
        let end_pos = if body.is_empty() {
            // If no body, use the end of the class signature
            parser.current_token().span.end
        } else {
            // Use the end of the last statement in the body
            let last_stmt = body.last().unwrap();

            parser.get_node_span(*last_stmt)?.end
        };

        // Create the span for the class declaration
        let span = Span::new(start_pos, end_pos);

        // Get any pending decorators
        let decorators = mem::take(&mut parser.context_stack.current_mut().decorator_stack);

        // Create the ClassDef node
        let mut class_def = Self::new(name, bases.clone(), body.clone());

        // Apply decorators if any
        if !decorators.is_empty() {
            class_def = class_def.with_decorators(decorators.clone());
        }

        // Allocate the node in the AST
        let node_id =
            parser.ast.alloc_node(NodeKind::Declaration, AnyNode::ClassDecl(class_def), span);

        // Set parent-child relationships
        for base in &bases {
            parser.set_parent(*base, node_id);
        }

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        // Set parent relationship for decorators
        for decorator in &decorators {
            parser.set_parent(*decorator, node_id);
        }

        // Pop the class context
        drop(parser.context_stack.pop());

        Ok(node_id)
    }
}
