//! Declaration node types
//!
//! This file contains all declaration types: functions, classes, variables, and type aliases.

use std::fmt;

use super::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

// ============================================================================
// AsyncFunctionDef
// ============================================================================

/// Async function definition in the AST (e.g. `async def func(params): body`).
#[derive(Debug, Clone)]
pub struct AsyncFunctionDecl {
    /// The ID of the interned function name
    pub name: SymbolID,
    /// The function parameters
    pub parameters: Vec<NodeID>,
    /// The function body statements
    pub body: Vec<NodeID>,
    /// Optional return type annotation
    pub return_type: Option<NodeID>,
    /// Optional function decorators
    pub decorators: Vec<NodeID>,
}

impl AsyncFunctionDecl {
    /// Creates a new async function definition
    #[must_use]
    pub const fn new(name: SymbolID, parameters: Vec<NodeID>, body: Vec<NodeID>) -> Self {
        Self { name, parameters, body, return_type: None, decorators: vec![] }
    }

    /// Sets the return type of this async function
    #[must_use]
    pub const fn with_return_type(mut self, return_type: NodeID) -> Self {
        self.return_type = Some(return_type);
        self
    }

    /// Adds decorators to this async function
    #[must_use]
    pub fn with_decorators(mut self, decorators: Vec<NodeID>) -> Self {
        self.decorators = decorators;
        self
    }
}

impl ASTNode for AsyncFunctionDecl {
    fn kind(&self) -> NodeKind { NodeKind::Declaration }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();
        children.extend(&self.decorators);
        children.extend(&self.parameters);
        if let Some(return_type) = self.return_type {
            children.push(return_type);
        }
        children.extend(&self.body);
        children
    }
}

impl_visitable!(AsyncFunctionDecl, visit_async_function_decl);

impl fmt::Display for AsyncFunctionDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "async def {}(...)", self.name)
    }
}

// ============================================================================
// ClassDef
// ============================================================================

/// Class definition in the AST (e.g. `class Name[(bases])]: body`).
#[derive(Debug, Clone)]
pub struct ClassDecl {
    /// The ID of the interned class name
    pub name: SymbolID,
    /// The base classes (if any)
    pub bases: Vec<NodeID>,
    /// The class body statements (methods, class variables, etc.)
    pub body: Vec<NodeID>,
    /// Optional class decorators
    pub decorators: Vec<NodeID>,
}

impl ClassDecl {
    /// Creates a new class definition
    #[must_use]
    pub const fn new(name: SymbolID, bases: Vec<NodeID>, body: Vec<NodeID>) -> Self {
        Self { name, bases, body, decorators: vec![] }
    }

    /// Adds decorators to this class
    #[must_use]
    pub fn with_decorators(mut self, decorators: Vec<NodeID>) -> Self {
        self.decorators = decorators;
        self
    }
}

impl ASTNode for ClassDecl {
    fn kind(&self) -> NodeKind { NodeKind::Declaration }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        children.extend(&self.decorators);
        children.extend(&self.bases);
        children.extend(&self.body);

        children
    }
}

impl_visitable!(ClassDecl, visit_class_decl);

impl fmt::Display for ClassDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "class {}(...)", self.name)
    }
}

// ============================================================================
// FunctionDef
// ============================================================================

/// Function definition in the AST (e.g. `def func(params): ...`).
#[derive(Debug, Clone)]
pub struct FunctionDecl {
    /// The ID of the interned function name
    pub name: SymbolID,
    /// The function parameters
    pub parameters: Vec<NodeID>,
    /// The function body statements
    pub body: Vec<NodeID>,
    /// Optional return type annotation
    pub return_type: Option<NodeID>,
    /// Optional function decorators
    pub decorators: Vec<NodeID>,
    /// Whether the function is async
    pub is_async: bool,
}

impl FunctionDecl {
    /// Creates a new function definition
    #[must_use]
    pub const fn new(name: SymbolID, parameters: Vec<NodeID>, body: Vec<NodeID>) -> Self {
        Self { name, parameters, body, return_type: None, decorators: vec![], is_async: false }
    }

    /// Sets the return type of this function
    #[must_use]
    pub const fn with_return_type(mut self, return_type: NodeID) -> Self {
        self.return_type = Some(return_type);
        self
    }

    /// Adds decorators to this function
    #[must_use]
    pub fn with_decorators(mut self, decorators: Vec<NodeID>) -> Self {
        self.decorators = decorators;
        self
    }

    /// Marks this function as async
    #[must_use]
    pub const fn as_async(mut self) -> Self {
        self.is_async = true;
        self
    }
}

impl ASTNode for FunctionDecl {
    fn kind(&self) -> NodeKind { NodeKind::Declaration }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        children.extend(&self.decorators);
        children.extend(&self.parameters);

        if let Some(return_type) = self.return_type {
            children.push(return_type);
        }

        children.extend(&self.body);

        children
    }
}

impl_visitable!(FunctionDecl, visit_function_decl);

impl fmt::Display for FunctionDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let async_prefix = if self.is_async { "async " } else { "" };

        write!(formatter, "{}def {}(...)", async_prefix, self.name)
    }
}

// ============================================================================
// TypeDef
// ============================================================================

/// Type definition in the AST (e.g. `type Alias = OriginalType`).
#[derive(Copy, Debug, Clone)]
pub struct TypeDecl {
    /// The ID of the interned type alias name
    pub name: SymbolID,
    /// The original type expression
    pub original_type: NodeID,
}

impl TypeDecl {
    /// Creates a new type definition
    #[must_use]
    pub const fn new(name: SymbolID, original_type: NodeID) -> Self { Self { name, original_type } }
}

impl ASTNode for TypeDecl {
    fn kind(&self) -> NodeKind { NodeKind::Declaration }

    fn children(&self) -> Vec<NodeID> { vec![self.original_type] }
}

impl_visitable!(TypeDecl, visit_type_decl);

impl fmt::Display for TypeDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "type {} = <type>", self.name)
    }
}

// ============================================================================
// VariableDecl
// ============================================================================

/// Variable definition in the AST (e.g. `x: int = 5`).
#[derive(Copy, Debug, Clone)]
pub struct VariableDecl {
    /// The ID of the interned variable name
    pub name: SymbolID,
    /// Optional type annotation
    pub type_annotation: Option<NodeID>,
    /// Optional initial value
    pub value: Option<NodeID>,
    /// Whether the variable is final (const)
    pub is_final: bool,
    /// Whether the variable is private
    pub is_private: bool,
}

impl VariableDecl {
    /// Creates a new variable definition
    #[must_use]
    pub const fn new(name: SymbolID) -> Self {
        Self { name, type_annotation: None, value: None, is_private: false, is_final: false }
    }

    /// Sets the type annotation of this variable
    #[must_use]
    pub const fn with_type(mut self, type_annotation: NodeID) -> Self {
        self.type_annotation = Some(type_annotation);
        self
    }

    /// Sets the initial value of this variable
    #[must_use]
    pub const fn with_value(mut self, value: NodeID) -> Self {
        self.value = Some(value);
        self
    }

    /// Marks this variable as final (const)
    #[must_use]
    pub const fn as_final(mut self) -> Self {
        self.is_final = true;
        self
    }

    /// Marks this variable as private
    #[must_use]
    pub const fn as_private(mut self) -> Self {
        self.is_private = true;
        self
    }
}

impl ASTNode for VariableDecl {
    fn kind(&self) -> NodeKind { NodeKind::Declaration }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();
        if let Some(type_id) = self.type_annotation {
            children.push(type_id);
        }
        if let Some(value_id) = self.value {
            children.push(value_id);
        }
        children
    }
}

impl_visitable!(VariableDecl, visit_variable_decl);

impl fmt::Display for VariableDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = if self.is_final { "const " } else { "" };
        write!(formatter, "{}{}", prefix, self.name)?;

        if self.type_annotation.is_some() {
            write!(formatter, ": <type>")?;
        }

        if self.value.is_some() {
            write!(formatter, " = <value>")?;
        }

        Ok(())
    }
}
