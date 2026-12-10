//! Declaration parsing for the Typhon programming language.
//!
//! This module handles parsing declarations of all types,
//! including function definitions, class definitions, and type definitions.
//! It also handles parsing decorators for function and class declarations.

use typhon_ast::nodes::{
    AnyNode,
    ClassDecl,
    FunctionDecl,
    NodeID,
    NodeKind,
    ParameterIdent,
    TypeDecl,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::Parser;
use crate::parser::context::{Context, ContextType};

impl Parser<'_> {
    /// Parse base classes for a class declaration.
    ///
    /// This parses a list of base classes separated by commas within parentheses.
    /// Base classes can be simple identifiers or complex expressions like attribute
    /// access or subscripted generics.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// base_classes: expression (`,` expression)* [`,`]
    /// ```
    ///
    /// ## Examples
    ///
    /// Single base class:
    ///
    /// ```python
    /// class Student(Person):
    ///     pass
    /// ```
    ///
    /// Multiple base classes:
    ///
    /// ```python
    /// class Employee(Person, Worker):
    ///     pass
    /// ```
    ///
    /// Generic base class:
    ///
    /// ```python
    /// class MyList(list[int]):
    ///     pass
    /// ```
    ///
    /// Module-qualified base class:
    ///
    /// ```python
    /// class MyException(exceptions.BaseException):
    ///     pass
    /// ```
    ///
    /// Trailing comma allowed:
    ///
    /// ```python
    /// class Multi(Base1, Base2, Base3,):
    ///     pass
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - A base class expression is invalid
    /// - Commas are missing between base classes
    /// - The closing parenthesis `)` is missing
    pub(super) fn parse_base_classes(&mut self) -> ParseResult<Vec<NodeID>> {
        let mut bases = vec![];

        // Empty base class list
        if self.check(TokenKind::RightParen) {
            self.skip(); // Consume ')'
            return Ok(bases);
        }

        // Loop until we hit the closing parenthesis
        loop {
            // Parse base class expression (typically an identifier, but could be more complex)
            let base = self.parse_expression()?;
            bases.push(base);

            // Check if we have more base classes
            if self.check(TokenKind::Comma) {
                self.skip(); // Consume ','

                // If we see a right paren after a comma, it's a trailing comma
                if self.check(TokenKind::RightParen) {
                    self.skip(); // Consume ')'
                    break;
                }
            } else {
                // If we don't see a comma, we should be at the end of the base class list
                self.expect(TokenKind::RightParen)?;
                break;
            }
        }

        Ok(bases)
    }

    /// Parse a declaration.
    ///
    /// This is the main entry point for parsing declarations. It handles
    /// decorators and dispatches to the appropriate declaration parser
    /// (function, class, or type) based on the current token.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// declaration: [decorators] (function_def | class_def | type_def)
    /// decorators: (`@` expression NEWLINE)+
    /// ```
    ///
    /// ## Examples
    ///
    /// Function declaration:
    ///
    /// ```python
    /// def greet(name: str) -> str:
    ///     return f"Hello, {name}!"
    /// ```
    ///
    /// Decorated function:
    ///
    /// ```python
    /// @staticmethod
    /// @cache
    /// def compute(x: int) -> int:
    ///     return x * 2
    /// ```
    ///
    /// Class declaration:
    ///
    /// ```python
    /// class MyClass(BaseClass):
    ///     pass
    /// ```
    ///
    /// Type alias declaration:
    ///
    /// ```python
    /// type Vector = list[float]
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - Decorators are present but not followed by a function or class
    /// - Type declarations have decorators (not allowed in Python)
    /// - No valid declaration keyword (`def`, `class`, `type`) is found
    /// - The specific declaration has syntax errors
    pub fn parse_declaration(&mut self) -> ParseResult<NodeID> {
        // Parse decorators if present
        while self.check(TokenKind::At) {
            let decorator = self.parse_decorator()?;
            self.context_stack.current_mut().decorator_stack.push(decorator);

            // Set the has_decorator flag
            self.context_stack.current_mut().flags.fn_modifiers.has_decorator = true;
        }

        // Check the current token to determine the type of declaration
        let result = match self.current_token().kind {
            TokenKind::Def => self.parse::<FunctionDecl>(),
            TokenKind::Class => self.parse::<ClassDecl>(),
            TokenKind::Identifier
                if self.current_token().lexeme == "type"
                    && self.peek_token().kind == TokenKind::Identifier =>
            {
                // Type declarations can't have decorators in Python
                if !self.context_stack.current().decorator_stack.is_empty() {
                    return Err(self.error("Type declarations cannot have decorators"));
                }

                self.parse::<TypeDecl>()
            }
            _ => {
                // If there are decorators but no valid declaration, report an error
                if self.context_stack.current().decorator_stack.is_empty() {
                    Err(self.error("Expected declaration (function, class, or type)"))
                } else {
                    Err(self.error("Expected function or class declaration after decorators"))
                }
            }
        };

        // Clear any pending decorators after parsing a declaration
        // (they're either consumed or an error was reported)
        self.context_stack.current_mut().decorator_stack.clear();

        result
    }

    /// Parse a decorator expression.
    ///
    /// Decorators modify the behavior of functions and classes. They can be
    /// simple identifiers, attribute access, or function calls that return
    /// decorator functions. Multiple decorators can be stacked and are applied
    /// in bottom-to-top order.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// decorator: `@` expression NEWLINE
    /// ```
    ///
    /// ## Examples
    ///
    /// Simple decorator:
    ///
    /// ```python
    /// @staticmethod
    /// def my_method():
    ///     pass
    /// ```
    ///
    /// Decorator with arguments:
    ///
    /// ```python
    /// @decorator(arg1, arg2)
    /// def my_function():
    ///     pass
    /// ```
    ///
    /// Attribute decorator:
    ///
    /// ```python
    /// @module.decorator
    /// def my_function():
    ///     pass
    /// ```
    ///
    /// Decorator with keyword arguments:
    ///
    /// ```python
    /// @app.route('/users', methods=['GET', 'POST'])
    /// def users():
    ///     pass
    /// ```
    ///
    /// Multiple stacked decorators (applied bottom-to-top):
    ///
    /// ```python
    /// @decorator1
    /// @decorator2
    /// @decorator3
    /// def my_function():
    ///     pass
    /// ```
    ///
    /// Class decorator:
    ///
    /// ```python
    /// @dataclass
    /// @frozen
    /// class Config:
    ///     host: str
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The `@` symbol is missing
    /// - The decorator expression is invalid
    /// - The newline after the decorator is missing
    fn parse_decorator(&mut self) -> ParseResult<NodeID> {
        // Consume the '@' token
        self.expect(TokenKind::At)?;

        // Parse the decorator expression
        let decorator = self.parse_expression()?;

        // Expect a newline after the decorator
        self.expect_statement_end()?;

        Ok(decorator)
    }

    /// Parse a parameter list for a function declaration.
    ///
    /// Function parameters can include positional, keyword-only (after `*`),
    /// variable positional (`*args`), and variable keyword (`**kwargs`) parameters.
    /// Each actual parameter requires a type annotation and may have a default value.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// parameter_list: [parameter (`,` parameter)*] [`,`]
    /// parameter: identifier `:` type [`=` default]
    ///          | `*` identifier `:` type
    ///          | `**` identifier `:` type
    ///          | `/`
    ///          | `*` `,` parameter (`,` parameter)*
    /// ```
    ///
    /// ## Examples
    ///
    /// Empty parameter list:
    ///
    /// ```python
    /// def func() -> None:
    ///     pass
    /// ```
    ///
    /// Parameters with type annotations:
    ///
    /// ```python
    /// def func(x: int, y: str, z: float) -> None:
    ///     pass
    /// ```
    ///
    /// Parameters with defaults:
    ///
    /// ```python
    /// def func(a: int, b: int = 10, c: str = "default") -> None:
    ///     pass
    /// ```
    ///
    /// Positional-only parameters (before `/`):
    ///
    /// ```python
    /// def func(x: int, y: int, /, scale: int) -> int:
    ///     return x + y * scale
    /// ```
    ///
    /// Keyword-only parameters (after `*`):
    ///
    /// ```python
    /// def func(a: str, *, b: bool, c: int = 10) -> None:
    ///     pass
    /// ```
    ///
    /// Variable parameters:
    ///
    /// ```python
    /// def func(*args: object, **kwargs: object) -> None:
    ///     pass
    /// ```
    ///
    /// Complete example:
    ///
    /// ```python
    /// def func(a: int, b: str = "default", *args: int, c: bool, **kwargs: str) -> None:
    ///     pass
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - A parameter name is missing or invalid
    /// - A parameter type annotation is missing
    /// - Type annotations have syntax errors
    /// - Default value expressions are invalid
    /// - The parameter list structure is malformed
    pub(super) fn parse_parameter_list(&mut self) -> ParseResult<Vec<NodeID>> {
        let mut parameters = vec![];
        let mut keyword_only = false;
        let mut positional_only_separator_seen = false;

        // Skip any leading newlines (implicit line continuation in parentheses)
        self.skip_newlines();

        // Empty parameter list
        if self.check(TokenKind::RightParen) {
            return Ok(parameters);
        }

        // Loop until we hit the closing parenthesis
        loop {
            // Skip newlines (implicit line continuation in parentheses)
            self.skip_newlines();

            // Check for positional-only marker
            if self.check(TokenKind::Slash) {
                if positional_only_separator_seen {
                    return Err(self.error("Duplicate positional-only separator"));
                }

                if keyword_only || parameters.is_empty() {
                    return Err(self.error("Invalid positional-only separator position"));
                }

                positional_only_separator_seen = true;

                self.skip();

                for &param_id in &parameters {
                    self.mark_parameter_positional_only(param_id)?;
                }

                self.skip_newlines();

                if self.check(TokenKind::RightParen) {
                    break;
                }

                if self.check(TokenKind::Comma) {
                    self.skip();
                    self.skip_newlines();

                    if self.check(TokenKind::RightParen) {
                        break;
                    }
                } else {
                    return Err(self.error("Expected comma after positional-only separator"));
                }

                continue;
            }

            // Check for *args (variable positional arguments)
            if self.check(TokenKind::Star) && self.peek_token().kind == TokenKind::Identifier {
                let param_id = self.parse_var_positional_parameter()?;

                parameters.push(param_id);

                keyword_only = true;

                // Check for continuation
                if self.check(TokenKind::Comma) {
                    self.skip(); // Consume ','

                    if self.check(TokenKind::RightParen) {
                        break;
                    }
                } else {
                    break;
                }

                continue;
            }

            // Check for **kwargs (variable keyword arguments)
            if self.check(TokenKind::DoubleStar) && self.peek_token().kind == TokenKind::Identifier
            {
                let param_id = self.parse_var_keyword_parameter()?;
                parameters.push(param_id);

                // Skip newlines after parsing the parameter (implicit line continuation in
                // parentheses)
                self.skip_newlines();

                // Check for continuation (trailing comma)
                if self.expect(TokenKind::Comma).is_ok() {
                    if self.check(TokenKind::RightParen) {
                        break;
                    }
                } else {
                    break;
                }

                continue;
            }

            // Check for bare '*' (keyword-only parameter marker)
            if self.check(TokenKind::Star) {
                if keyword_only {
                    return Err(self.error("Duplicate keyword-only separator"));
                }

                self.skip(); // Consume '*'
                keyword_only = true;

                // After '*', if there's a comma, continue to next parameter
                if self.check(TokenKind::Comma) {
                    self.skip(); // Consume ','

                    // If we see a right paren after comma, it's a trailing comma
                    if self.check(TokenKind::RightParen) {
                        break;
                    }

                    // Continue to parse the next parameter (which must be keyword-only)
                    continue;
                } else if self.check(TokenKind::RightParen) {
                    // End of parameter list
                    break;
                }

                // The next token should be an identifier for a keyword-only parameter
                // Continue to parse it normally
            }

            // Get the start position of the parameter
            let start_pos = self.current_token().span.start;

            // Parse parameter name
            let name = if self.matches(&[TokenKind::Identifier, TokenKind::Underscore]) {
                self.current_token().lexeme.to_string()
            } else {
                return Err(self.error("Expected parameter name"));
            };

            self.skip(); // Consume the parameter name

            // Parse required type annotation
            if !self.check(TokenKind::Colon) {
                return Err(self.error("Expected type annotation for parameter"));
            }

            self.skip(); // Consume ':'

            // Push type annotation context
            self.context_stack.push(Context::new(
                ContextType::TypeAnnotation,
                None,
                self.context_stack.current_indent_level(),
            ));

            let type_annotation = self.parse_expression()?;

            // Pop type annotation context
            drop(self.context_stack.pop());

            // Parse optional default value
            let default_value = if self.check(TokenKind::Assign) {
                self.skip(); // Consume '='

                // Set the flag to indicate we're in a default argument
                let old_in_default_arg = self.context_stack.current_mut().flags.in_default_arg;
                self.context_stack.current_mut().flags.in_default_arg = true;

                let default_expr = self.parse_expression()?;

                // Restore the flag
                self.context_stack.current_mut().flags.in_default_arg = old_in_default_arg;

                Some(default_expr)
            } else {
                None
            };

            // Create the span for the parameter
            let end_pos = match default_value {
                Some(def) => self.get_node_span(def)?.end,
                None => self.get_node_span(type_annotation)?.end,
            };
            let span = Span::new(start_pos, end_pos);

            // Create the parameter node
            let name = self.ast.intern(name);
            let mut param = ParameterIdent::new(name).with_type(type_annotation);

            if keyword_only {
                param = param.as_keyword_only();
            }

            if let Some(def) = default_value {
                param = param.with_default(def);
            }

            // Allocate the node in the AST
            let param_id =
                self.ast.alloc_node(NodeKind::Identifier, AnyNode::ParameterIdent(param), span);

            // Set parent-child relationships for type annotation and default value
            self.set_parent(type_annotation, param_id);

            if let Some(def) = default_value {
                self.set_parent(def, param_id);
            }

            // Add the parameter to the list
            parameters.push(param_id);

            // Check if we have more parameters
            if self.check(TokenKind::Comma) {
                self.skip(); // Consume ','

                // If we see a right paren after a comma, it's a trailing comma
                if self.check(TokenKind::RightParen) {
                    break;
                }
            } else {
                // If we don't see a comma, we should be at the end of the parameter list
                break;
            }
        }

        Ok(parameters)
    }

    /// Parse a `**kwargs` parameter (variable keyword arguments).
    ///
    /// Variable keyword parameters capture all remaining keyword arguments
    /// that weren't matched by other parameters. They are collected into
    /// a dictionary within the function.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// var_keyword_param: `**` identifier [`:` type]
    /// ```
    ///
    /// ## Examples
    ///
    /// Simple **kwargs parameter:
    ///
    /// ```python
    /// def func(**kwargs: object) -> None:
    ///     pass
    /// ```
    ///
    /// **kwargs with type annotation:
    ///
    /// ```python
    /// def func(**kwargs: str) -> None:
    ///     pass
    /// ```
    ///
    /// Combined with other parameters:
    ///
    /// ```python
    /// def func(a: int, b: str = "default", *args: str, **kwargs: object) -> None:
    ///     pass
    /// ```
    ///
    /// **kwargs in async function:
    ///
    /// ```python
    /// async def fetch(**options: Any) -> None:
    ///     pass
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The `**` token is missing or malformed
    /// - The parameter name (identifier) is missing
    /// - The type annotation is missing or has syntax errors
    pub(super) fn parse_var_keyword_parameter(&mut self) -> ParseResult<NodeID> {
        // Consume '**'
        let double_star = self.consume(TokenKind::DoubleStar)?;

        // Consume the identifier
        let ident = self.consume(TokenKind::Identifier)?;

        // **kwargs requires a type annotation in Typhon
        if !self.check(TokenKind::Colon) {
            return Err(self.error("Expected type annotation for **kwargs parameter"));
        }

        self.skip(); // Consume ':'

        // Push type annotation context
        self.context_stack.push(Context::new(
            ContextType::TypeAnnotation,
            None,
            self.context_stack.current_indent_level(),
        ));

        let type_annotation = self.parse_expression()?;

        // Skip newlines after type annotation (implicit line continuation in parentheses)
        self.skip_newlines();

        // Pop type annotation context
        drop(self.context_stack.pop());

        let end_pos = self.get_node_span(type_annotation)?.end;
        let span = Span::new(double_star.span().start, end_pos);
        let name = self.ast.intern(ident.lexeme());
        let mut param = ParameterIdent::new(name).with_type(type_annotation);
        param.var_keyword = true;

        let param_id =
            self.ast.alloc_node(NodeKind::Identifier, AnyNode::ParameterIdent(param), span);

        self.set_parent(type_annotation, param_id);

        Ok(param_id)
    }

    /// Parse a `*args` parameter (variable positional arguments).
    ///
    /// Variable positional parameters capture all remaining positional
    /// arguments that weren't matched by other parameters. They are
    /// collected into a tuple within the function.
    ///
    /// ## Grammar
    ///
    /// ```ebnf
    /// var_positional_param: `*` identifier [`:` type]
    /// ```
    ///
    /// ## Examples
    ///
    /// Simple *args parameter:
    ///
    /// ```python
    /// def func(*args: object) -> None:
    ///     pass
    /// ```
    ///
    /// *args with type annotation:
    ///
    /// ```python
    /// def func(*args: int) -> None:
    ///     pass
    /// ```
    ///
    /// Combined with other parameters:
    ///
    /// ```python
    /// def func(a: int, *args: str, b: bool = True) -> None:
    ///     pass
    /// ```
    ///
    /// *args before keyword-only parameters:
    ///
    /// ```python
    /// def func(*args: object, kwonly: str) -> None:
    ///     pass
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns [`ParseError`](crate::diagnostics::ParseError) if:
    ///
    /// - The `*` token is missing or malformed
    /// - The parameter name (identifier) is missing
    /// - The type annotation is missing or has syntax errors
    pub(super) fn parse_var_positional_parameter(&mut self) -> ParseResult<NodeID> {
        // Consume '*'
        let star = self.consume(TokenKind::Star)?;

        // Consume the identifier
        let ident = self.consume(TokenKind::Identifier)?;

        // *args requires a type annotation in Typhon
        if !self.check(TokenKind::Colon) {
            return Err(self.error("Expected type annotation for *args parameter"));
        }

        self.skip(); // Consume ':'

        // Push type annotation context
        self.context_stack.push(Context::new(
            ContextType::TypeAnnotation,
            None,
            self.context_stack.current_indent_level(),
        ));

        let type_annotation = self.parse_expression()?;

        // Skip newlines after type annotation (implicit line continuation in parentheses)
        // Do this BEFORE restoring the flag so skip_newlines can use the flag if needed
        self.skip_newlines();

        // Pop type annotation context
        drop(self.context_stack.pop());

        let end_pos = self.get_node_span(type_annotation)?.end;
        let span = Span::new(star.span().start, end_pos);
        let name = self.ast.intern(ident.lexeme());
        let mut param = ParameterIdent::new(name).with_type(type_annotation);

        param.var_positional = true;

        let param_id =
            self.ast.alloc_node(NodeKind::Identifier, AnyNode::ParameterIdent(param), span);

        self.set_parent(type_annotation, param_id);

        Ok(param_id)
    }

    fn mark_parameter_positional_only(&mut self, param_id: NodeID) -> ParseResult<()> {
        let Some(node) = self.ast.get_node_mut(param_id) else {
            return Err(self.error("Expected parameter node"));
        };

        let AnyNode::ParameterIdent(param) = &mut node.data else {
            return Err(self.error("Expected parameter node"));
        };

        param.positional_only = true;

        Ok(())
    }
}
