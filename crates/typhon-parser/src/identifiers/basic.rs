//! Basic identifier parsing for the Typhon programming language.

use typhon_ast::expressions::VariableExpr;
use typhon_ast::identifiers::BasicIdent;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;

use crate::diagnostics::ParseResult;
use crate::parser::Parser;

impl Parser<'_> {
    /// Parse an identifier (dispatches based on context).
    ///
    /// This method parses a standard identifier token and creates the appropriate
    /// AST node based on the context. Identifiers are fundamental building blocks
    /// used for variable names, function names, class names, and more. The naming
    /// convention (private, constant, etc.) is determined by the identifier's
    /// name string, not by the token type.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// identifier: (letter | `_`) (letter | digit | `_`)*
    /// ```
    ///
    /// ## Examples
    ///
    /// Simple identifier:
    ///
    /// ```python
    /// x
    /// ```
    ///
    /// Snake case identifier:
    ///
    /// ```python
    /// my_variable
    /// ```
    ///
    /// Camel case identifier:
    ///
    /// ```python
    /// myClassName
    /// ```
    ///
    /// Constant style (uppercase):
    ///
    /// ```python
    /// MAX_SIZE
    /// ```
    ///
    /// Private identifier (by convention):
    ///
    /// ```python
    /// _private_var
    /// ```
    ///
    /// Underscore only:
    ///
    /// ```python
    /// _
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The current token is not a valid identifier
    /// - The current token is not an underscore token
    pub fn parse_identifier(&mut self) -> ParseResult<NodeId> {
        // Accept both Identifier and Underscore tokens as identifiers
        if !self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
            let message = format!("Expected identifier, found {}", self.current.kind);

            return Err(self.error(&message));
        }

        // Get the identifier name and span
        let token = self.current.clone();
        let name = self.ast.intern(token.lexeme);
        let span = Self::token_to_span(&token);

        // Consume the identifier token
        self.skip();

        // Create the basic identifier node
        let identifier = BasicIdent::new(name);

        // Allocate the node in the AST
        let node_id =
            self.ast.alloc_node(NodeKind::Identifier, AnyNode::BasicIdent(identifier), span);

        Ok(node_id)
    }

    /// Parse a module name identifier (for import statements).
    ///
    /// Module identifiers are used in import statements to specify which
    /// module or package to import. They follow standard Python identifier
    /// rules but are used specifically in the context of module imports.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// module_identifier: identifier
    /// ```
    ///
    /// ## Examples
    ///
    /// Simple module name:
    ///
    /// ```python
    /// import math
    /// ```
    ///
    /// Package submodule:
    ///
    /// ```python
    /// import os.path
    /// ```
    ///
    /// Import with alias:
    ///
    /// ```python
    /// import numpy as np
    /// ```
    ///
    /// From import:
    ///
    /// ```python
    /// from collections import defaultdict
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The current token is not an identifier
    /// - Expected module name is missing
    pub fn parse_module_identifier(&mut self) -> ParseResult<NodeId> {
        // Ensure we have an identifier
        if self.current.kind != TokenKind::Identifier {
            return Err(self.error("Expected module name"));
        }

        // Get the identifier name and span
        let token = self.current.clone();
        let name = self.ast.intern(token.lexeme);
        let span = Self::token_to_span(&token);

        // Consume the module name
        self.skip();

        // Create the identifier node
        let identifier = BasicIdent::new(name);

        // Allocate the node in the AST
        let node_id =
            self.ast.alloc_node(NodeKind::Identifier, AnyNode::BasicIdent(identifier), span);

        Ok(node_id)
    }

    /// Parse a soft keyword as an identifier.
    ///
    /// Soft keywords like `type`, `match`, and `case` can be used as identifiers
    /// in expression contexts, but act as keywords in specific statement contexts.
    /// This allows backward compatibility with code that uses these names as
    /// variable names while still supporting the new syntax features.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// soft_keyword_identifier: `type` | `match` | `case`
    /// ```
    ///
    /// ## Examples
    ///
    /// Using 'type' as variable:
    ///
    /// ```python
    /// type = str  # 'type' used as identifier
    /// ```
    ///
    /// Using 'match' as variable:
    ///
    /// ```python
    /// match = re.search(pattern, text)
    /// ```
    ///
    /// Using 'case' as variable:
    ///
    /// ```python
    /// case = "upper"
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The current token is not `type`, `match`, or `case`
    pub fn parse_soft_keyword_as_identifier(&mut self) -> ParseResult<NodeId> {
        // Verify we have a soft keyword token
        if !self.matches(&[TokenKind::Type, TokenKind::Match, TokenKind::Case]) {
            return Err(self.error("Expected soft keyword"));
        }

        // Get the keyword name and span
        let token = self.current.clone();
        let name = self.ast.intern(token.lexeme);
        let span = Self::token_to_span(&token);

        // Consume the soft keyword token
        self.skip();

        // Create the variable identifier node (soft keywords act as regular names in expressions)
        let variable = VariableExpr::new(name);

        // Allocate the node in the AST
        let node_id =
            self.ast.alloc_node(NodeKind::Expression, AnyNode::VariableExpr(variable), span);

        Ok(node_id)
    }

    /// Parse a type identifier (name used in type annotations).
    ///
    /// Type identifiers are used in type annotations to reference types.
    /// They can be built-in types, user-defined classes, or type aliases.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// type_identifier: identifier
    /// ```
    ///
    /// ## Examples
    ///
    /// Built-in type:
    ///
    /// ```python
    /// x: int = 5
    /// ```
    ///
    /// User-defined class:
    ///
    /// ```python
    /// user: User = User()
    /// ```
    ///
    /// Generic type:
    ///
    /// ```python
    /// items: list[str] = []
    /// ```
    ///
    /// Optional type:
    ///
    /// ```python
    /// value: Optional[int] = None
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The current token is not an identifier
    /// - Expected type name is missing
    pub fn parse_type_identifier(&mut self) -> ParseResult<NodeId> {
        // Ensure we have an identifier
        if self.current.kind != TokenKind::Identifier {
            return Err(self.error("Expected type name"));
        }

        // Get the identifier name and span
        let token = self.current.clone();
        let name = self.ast.intern(token.lexeme);
        let span = Self::token_to_span(&token);

        // Consume the identifier token
        self.skip();

        // Create the identifier node
        let identifier = BasicIdent::new(name);

        // Allocate the node in the AST
        let node_id =
            self.ast.alloc_node(NodeKind::Declaration, AnyNode::BasicIdent(identifier), span);

        Ok(node_id)
    }
}
