//! Function declaration node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

/// Async function definition in the AST (e.g. `async def func(params): body`).
#[derive(Debug, Clone)]
pub struct AsyncFunctionDecl {
    /// The function body statements
    pub body: Vec<NodeId>,
    /// Optional function decorators
    pub decorators: Vec<NodeId>,
    /// The ID of the interned function name
    pub name: SymbolId,
    /// The function parameters
    pub parameters: Vec<NodeId>,
    /// Optional return type annotation
    pub return_type: Option<NodeId>,
}

impl AsyncFunctionDecl {
    /// Creates a new async function definition
    #[must_use]
    pub const fn new(name: SymbolId, parameters: Vec<NodeId>, body: Vec<NodeId>) -> Self {
        Self { body, decorators: vec![], name, parameters, return_type: None }
    }

    /// Adds decorators to this async function
    #[must_use]
    pub fn with_decorators(mut self, decorators: Vec<NodeId>) -> Self {
        self.decorators = decorators;

        self
    }

    /// Sets the return type of this async function
    #[must_use]
    pub const fn with_return_type(mut self, return_type: NodeId) -> Self {
        self.return_type = Some(return_type);

        self
    }
}

impl AstNode for AsyncFunctionDecl {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![];

        children.extend(&self.decorators);
        children.extend(&self.parameters);

        if let Some(return_type) = self.return_type {
            children.push(return_type);
        }

        children.extend(&self.body);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }
}

impl fmt::Display for AsyncFunctionDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "async def {}(...)", self.name)
    }
}

/// Function definition in the AST (e.g. `def func(params): ...`).
#[derive(Debug, Clone)]
pub struct FunctionDecl {
    /// The function body statements
    pub body: Vec<NodeId>,
    /// Optional function decorators
    pub decorators: Vec<NodeId>,
    /// Whether the function is async
    pub is_async: bool,
    /// The ID of the interned function name
    pub name: SymbolId,
    /// The function parameters
    pub parameters: Vec<NodeId>,
    /// Optional return type annotation
    pub return_type: Option<NodeId>,
}

impl FunctionDecl {
    /// Creates a new function definition
    #[must_use]
    pub const fn new(name: SymbolId, parameters: Vec<NodeId>, body: Vec<NodeId>) -> Self {
        Self { body, decorators: vec![], is_async: false, name, parameters, return_type: None }
    }

    /// Marks this function as async
    #[must_use]
    pub const fn with_async(mut self) -> Self {
        self.is_async = true;

        self
    }

    /// Adds decorators to this function
    #[must_use]
    pub fn with_decorators(mut self, decorators: Vec<NodeId>) -> Self {
        self.decorators = decorators;

        self
    }

    /// Sets the return type of this function
    #[must_use]
    pub const fn with_return_type(mut self, return_type: NodeId) -> Self {
        self.return_type = Some(return_type);

        self
    }
}

impl AstNode for FunctionDecl {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![];

        children.extend(&self.decorators);
        children.extend(&self.parameters);

        if let Some(return_type) = self.return_type {
            children.push(return_type);
        }

        children.extend(&self.body);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }
}

impl fmt::Display for FunctionDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let async_prefix = if self.is_async { "async " } else { "" };

        write!(formatter, "{}def {}(...)", async_prefix, self.name)
    }
}
