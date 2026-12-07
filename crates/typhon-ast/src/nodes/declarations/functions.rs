//! Function declaration node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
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
    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }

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
    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }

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
