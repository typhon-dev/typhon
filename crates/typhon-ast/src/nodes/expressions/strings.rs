//! String expression node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

// ============================================================================
// Formatted Strings
// ============================================================================

/// A part of a formatted string (f-string), which can be either a literal text segment
/// or an expression to be evaluated and formatted.
#[derive(Debug, Clone)]
pub enum FmtStringPart {
    /// A literal text segment
    Literal(String),
    /// An expression to be evaluated and formatted
    Expression(NodeID),
}

/// Represents a formatted string expression in the AST (e.g. `f"Hello {name}"`).
#[derive(Debug, Clone)]
pub struct FmtStringExpr {
    /// The parts that make up the formatted string
    pub parts: Vec<FmtStringPart>,
    /// Whether this is a raw f-string (rf-string or fr-string)
    pub is_raw: bool,
}

impl FmtStringExpr {
    /// Creates a new formatted string expression
    #[must_use]
    pub const fn new(parts: Vec<FmtStringPart>, is_raw: bool) -> Self {
        Self { parts, is_raw }
    }
}

impl ASTNode for FmtStringExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        for part in &self.parts {
            if let FmtStringPart::Expression(expr) = part {
                children.push(*expr);
            }
        }

        children
    }
}

impl_visitable!(FmtStringExpr, visit_fmt_string_expr);

impl fmt::Display for FmtStringExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = if self.is_raw { "rf" } else { "f" };
        write!(formatter, "{prefix}\"...\"")
    }
}

// ============================================================================
// Template Strings
// ============================================================================

/// A part of a template string, which can be either a literal text segment
/// or an expression to be evaluated.
#[derive(Debug, Clone)]
pub enum TemplateStringPart {
    /// A literal text segment
    Literal(String),
    /// An expression to be evaluated
    Expression(NodeID),
}

/// Represents a template string in the AST (e.g. `t"Hello {name}"`).
///
/// Template strings allow embedding expressions within string literals
#[derive(Debug, Clone)]
pub struct TemplateStringExpr {
    /// The parts that make up the template string
    pub parts: Vec<TemplateStringPart>,
}

impl TemplateStringExpr {
    /// Creates a new template string
    #[must_use]
    pub const fn new(parts: Vec<TemplateStringPart>) -> Self {
        Self { parts }
    }
}

impl ASTNode for TemplateStringExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        for part in &self.parts {
            if let TemplateStringPart::Expression(expr) = part {
                children.push(*expr);
            }
        }

        children
    }
}

impl_visitable!(TemplateStringExpr, visit_template_string_expr);

impl fmt::Display for TemplateStringExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`...`")
    }
}
