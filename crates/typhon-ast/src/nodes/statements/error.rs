//! Error handling statement node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

/// Except handler (e.g. `except Exception as e: ...`).
#[derive(Debug, Clone)]
pub struct ExceptHandler {
    /// The type of exception to catch (None for bare except:)
    pub exception_type: Option<NodeID>,
    /// The name to bind the exception to (as e)
    pub name: Option<NodeID>,
    /// The body of the except handler
    pub body: Vec<NodeID>,
}

impl ExceptHandler {
    /// Creates a new except handler
    #[must_use]
    pub const fn new(body: Vec<NodeID>) -> Self {
        Self { exception_type: None, name: None, body }
    }

    /// Sets the exception type of this except handler
    #[must_use]
    pub const fn with_exception_type(mut self, exception_type: NodeID) -> Self {
        self.exception_type = Some(exception_type);
        self
    }

    /// Sets the name of this except handler
    #[must_use]
    pub const fn with_name(mut self, name: NodeID) -> Self {
        self.name = Some(name);
        self
    }
}

impl ASTNode for ExceptHandler {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        if let Some(exception_type) = self.exception_type {
            children.push(exception_type);
        }

        if let Some(name) = self.name {
            children.push(name);
        }

        children.extend(&self.body);
        children
    }
}

impl_visitable!(ExceptHandler, visit_except_handler);

impl fmt::Display for ExceptHandler {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ExceptHandler")
    }
}

// ============================================================================
// Raise Statement
// ============================================================================

/// Raise statement (e.g. `raise Exception`).
#[derive(Clone, Copy, Debug, Default)]
pub struct RaiseStmt {
    /// The exception expression to raise (None for bare raise to re-raise)
    pub exception: Option<NodeID>,
    /// The cause of the exception (from clause)
    pub cause: Option<NodeID>,
}

impl RaiseStmt {
    /// Creates a new raise statement
    #[must_use]
    pub const fn new() -> Self {
        Self { exception: None, cause: None }
    }

    /// Sets the cause of this raise statement
    #[must_use]
    pub const fn with_cause(mut self, cause: Option<NodeID>) -> Self {
        self.cause = cause;
        self
    }

    /// Sets the exception of this raise statement
    #[must_use]
    pub const fn with_exception(mut self, exception: Option<NodeID>) -> Self {
        self.exception = exception;
        self
    }
}

impl ASTNode for RaiseStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        if let Some(exception) = self.exception {
            children.push(exception);
        }

        if let Some(cause) = self.cause {
            children.push(cause);
        }

        children
    }
}

impl_visitable!(RaiseStmt, visit_raise_stmt);

impl fmt::Display for RaiseStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Raise")
    }
}

// ============================================================================
// Try Statement
// ============================================================================

/// Try statement (e.g. `try: ... except: ... else: ... finally: ...`).
#[derive(Debug, Clone)]
pub struct TryStmt {
    /// The body of the try block
    pub body: Vec<NodeID>,
    /// The except handlers of the try statement
    pub handlers: Vec<NodeID>,
    /// The optional else body of the try statement (executed when no exception is raised)
    pub else_body: Option<Vec<NodeID>>,
    /// The optional finally body of the try statement (executed regardless of whether an exception
    /// is raised)
    pub finally_body: Option<Vec<NodeID>>,
}

impl TryStmt {
    /// Creates a new try statement
    #[must_use]
    pub const fn new(body: Vec<NodeID>, handlers: Vec<NodeID>) -> Self {
        Self { body, handlers, else_body: None, finally_body: None }
    }

    /// Sets the else body of this try statement
    #[must_use]
    pub fn with_else_body(mut self, else_body: Vec<NodeID>) -> Self {
        self.else_body = Some(else_body);
        self
    }

    /// Sets the finally body of this try statement
    #[must_use]
    pub fn with_finally_body(mut self, finally_body: Vec<NodeID>) -> Self {
        self.finally_body = Some(finally_body);
        self
    }
}

impl ASTNode for TryStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        children.extend(&self.body);
        children.extend(&self.handlers);

        if let Some(else_body) = &self.else_body {
            children.extend(else_body);
        }

        if let Some(finally_body) = &self.finally_body {
            children.extend(finally_body);
        }

        children
    }
}

impl_visitable!(TryStmt, visit_try_stmt);

impl fmt::Display for TryStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Try")
    }
}
