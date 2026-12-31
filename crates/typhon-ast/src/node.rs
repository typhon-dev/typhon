//! Common AST node payloads, family tags, arena handles, and the shared node trait.

use std::{fmt, process};

use typhon_source::types::Span;

use crate::declarations::{AsyncFunctionDecl, ClassDecl, FunctionDecl, TypeDecl, VariableDecl};
use crate::expressions::{
    ArgumentExpr,
    AssignmentExpr,
    AttributeExpr,
    AwaitExpr,
    BinaryOpExpr,
    CallExpr,
    DictComprehensionExpr,
    DictExpr,
    FmtStringExpr,
    GeneratorExpr,
    GroupingExpr,
    LambdaExpr,
    ListComprehensionExpr,
    ListExpr,
    LiteralExpr,
    SetComprehensionExpr,
    SetExpr,
    SliceExpr,
    StarredExpr,
    SubscriptionExpr,
    TemplateStringExpr,
    TernaryExpr,
    TupleExpr,
    UnaryOpExpr,
    VariableExpr,
    YieldExpr,
    YieldFromExpr,
};
use crate::identifiers::{BasicIdent, ParameterIdent};
use crate::modules::{FromImportStmt, ImportStmt, Module};
use crate::patterns::{
    AsPattern,
    ClassPattern,
    IdentifierPattern,
    LiteralPattern,
    MappingPattern,
    MatchCase,
    MatchStmt,
    OrPattern,
    SequencePattern,
    WildcardPattern,
};
use crate::statements::{
    AnnotatedAssignmentStmt,
    AssertStmt,
    AssignmentStmt,
    AsyncForStmt,
    AsyncWithStmt,
    AugmentedAssignmentStmt,
    BreakStmt,
    ContinueStmt,
    DeleteStmt,
    ExceptHandler,
    ExpressionStmt,
    ForStmt,
    GlobalStmt,
    IfStmt,
    NonlocalStmt,
    PassStmt,
    RaiseStmt,
    ReturnStmt,
    TryStmt,
    WhileStmt,
    WithStmt,
};
use crate::types::{CallableType, GenericType, LiteralType, TupleType, UnionType};

/// Main AST node type - discriminated union with all node variants
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "AST node variants are grouped by node family to mirror module organization"
)]
#[derive(Debug, Clone)]
pub enum AnyNode {
    /// Annotated assignment to a non-bare target.
    AnnotatedAssignmentStmt(AnnotatedAssignmentStmt),
    /// Function argument (e.g. `name=value`)
    ArgumentExpr(ArgumentExpr),
    /// AS pattern (e.g. `case pattern as name:`)
    AsPattern(AsPattern),
    /// Assert statements
    AssertStmt(AssertStmt),
    /// Assignment expressions (e.g. `x = value`)
    AssignmentExpr(AssignmentExpr),
    /// Assignment statements
    AssignmentStmt(AssignmentStmt),
    /// Async function definitions
    AsyncFunctionDecl(AsyncFunctionDecl),
    /// Async for loops (e.g. `async for item in async_iterable:`)
    AsyncForStmt(AsyncForStmt),
    /// Async with statements (e.g. `async with ctx as var:`)
    AsyncWithStmt(AsyncWithStmt),
    /// Attribute access (e.g. `obj.attr`)
    AttributeExpr(AttributeExpr),
    /// Augmented assignment statements (e.g. `x += value`)
    AugmentedAssignmentStmt(AugmentedAssignmentStmt),
    /// Await expressions
    AwaitExpr(AwaitExpr),
    /// Binary operations (e.g. `a + b`)
    BinaryOpExpr(BinaryOpExpr),
    /// Break statements
    BreakStmt(BreakStmt),
    /// Function calls (e.g. `func(a, b)`)
    CallExpr(CallExpr),
    /// Callable type (e.g. `Callable[[int, str], bool]`)
    CallableType(CallableType),
    /// A case statement for a match block (e.g. `case [x, y, z, *rest]:`)
    MatchCase(MatchCase),
    /// Class definitions
    ClassDecl(ClassDecl),
    /// Class pattern (e.g. `case Point(x=0, y=0):`)
    ClassPattern(ClassPattern),
    /// Continue statements
    ContinueStmt(ContinueStmt),
    /// Delete statements (e.g. `del x, y, z`)
    DeleteStmt(DeleteStmt),
    /// Dictionary expressions (e.g. `{key: value, ...}`)
    DictExpr(DictExpr),
    /// Dictionary comprehension expressions (e.g. `{key: value for (key, value) in items}`)
    DictComprehensionExpr(DictComprehensionExpr),
    /// Exception handler (for try statements)
    ExceptHandler(ExceptHandler),
    /// Expression statements
    ExpressionStmt(ExpressionStmt),
    /// Format string expressions (e.g. `f"User {name}"`)
    FmtStringExpr(FmtStringExpr),
    /// For loops
    ForStmt(ForStmt),
    /// Global declarations (e.g. `global x, y, z`)
    GlobalStmt(GlobalStmt),
    /// From-import statement
    FromImportStmt(FromImportStmt),
    /// Function definitions
    FunctionDecl(FunctionDecl),
    /// Generator expressions (e.g. `(x for x in range(10))`)
    GeneratorExpr(GeneratorExpr),
    /// Generic type (e.g. `List[int]`)
    GenericType(GenericType),
    /// Grouping expressions (e.g. `(x + y) * z`)
    GroupingExpr(GroupingExpr),
    /// A unified identifier node (naming conventions determined by helper methods)
    BasicIdent(BasicIdent),
    /// Identifier pattern (e.g. `case x:`)
    IdentifierPattern(IdentifierPattern),
    /// If statements
    IfStmt(IfStmt),
    /// Import statements
    ImportStmt(ImportStmt),
    /// Lambda expressions (e.g. `lambda x: x+1`)
    LambdaExpr(LambdaExpr),
    /// List expressions (e.g. `[1, 2, 3]`)
    ListExpr(ListExpr),
    /// List comprehension expressions (e.g. `[value for value in items]`)
    ListComprehensionExpr(ListComprehensionExpr),
    /// Literal values (e.g. `42`, `"hello"`, `True`)
    LiteralExpr(LiteralExpr),
    /// Literal pattern (e.g. `case 42:`, `case "hello":`)
    LiteralPattern(LiteralPattern),
    /// Literal type (e.g. `Literal["red", "green", "blue"]`)
    LiteralType(LiteralType),
    /// Mapping pattern (e.g. `case {"key": value, **rest}:`)
    MappingPattern(MappingPattern),
    /// A match statement (e.g. `match x:`)
    MatchStmt(MatchStmt),
    /// Module node
    Module(Module),
    /// Nonlocal declarations (e.g. `nonlocal x, y, z`)
    NonlocalStmt(NonlocalStmt),
    /// OR pattern (e.g. `case 1 | 2 | 3:`)
    OrPattern(OrPattern),
    /// A parameter in a function or method.
    ParameterIdent(ParameterIdent),
    /// Pass statements
    PassStmt(PassStmt),
    /// Raise statements
    RaiseStmt(RaiseStmt),
    /// Return statements
    ReturnStmt(ReturnStmt),
    /// Sequence pattern (e.g. `case [a, b, *rest]:`)
    SequencePattern(SequencePattern),
    /// Set expressions (e.g. `{1, 2, 3}`)
    SetExpr(SetExpr),
    /// Set comprehension expressions (e.g. `{value for value in items}`)
    SetComprehensionExpr(SetComprehensionExpr),
    /// Slice expressions (e.g. `start:stop:step`)
    SliceExpr(SliceExpr),
    /// Starred expressions (e.g `*args`, `**kwargs`)
    StarredExpr(StarredExpr),
    /// Subscript operations (e.g. `arr[i]`)
    SubscriptionExpr(SubscriptionExpr),
    /// Template string expressions (e.g. `t"User {name}"`)
    TemplateStringExpr(TemplateStringExpr),
    /// Ternary expressions (e.g. `value if condition else other_value`)
    TernaryExpr(TernaryExpr),
    /// Try statements
    TryStmt(TryStmt),
    /// Tuple expressions (e.g. `(1, 2, 3)`)
    TupleExpr(TupleExpr),
    /// Tuple type (e.g. `tuple[int, str, float]`)
    TupleType(TupleType),
    /// Type definitions (aliases)
    TypeDecl(TypeDecl),
    /// Unary operations (e.g. `-a`, `not b`)
    UnaryOpExpr(UnaryOpExpr),
    /// Union type (e.g. `int | str`)
    UnionType(UnionType),
    /// Variable definitions
    VariableDecl(VariableDecl),
    /// A variable reference in an expression.
    VariableExpr(VariableExpr),
    /// While loops
    WhileStmt(WhileStmt),
    /// Wildcard pattern (e.g. `case _:`)
    WildcardPattern(WildcardPattern),
    /// With statements (e.g. `with open('file.txt') as f:`)
    WithStmt(WithStmt),
    /// Yield expressions
    YieldExpr(YieldExpr),
    /// Yield from expressions
    YieldFromExpr(YieldFromExpr),
}

/// A type-safe identifier for nodes in the AST arena.
///
/// `NodeId` is a handle that uniquely identifies a node in the arena. It includes
/// a generation counter to prevent use-after-free bugs.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct NodeId {
    /// The generation counter for this node.
    pub(crate) generation: u32,
    /// The index of the node in the arena.
    pub(crate) index: u32,
}

impl NodeId {
    /// Creates a new `NodeId` with the given index and generation.
    #[must_use]
    pub const fn new(index: u32, generation: u32) -> Self {
        Self { generation, index }
    }

    /// Creates a placeholder `NodeId` for struct initialization.
    ///
    /// This is used when creating AST node structs that need an ID field
    /// before being allocated. The actual `NodeId` returned by `alloc_node()`
    /// should be used for references.
    #[must_use]
    pub const fn placeholder() -> Self {
        Self { generation: 0, index: 0 }
    }

    /// Returns the generation of this node.
    #[must_use]
    pub const fn generation(self) -> u32 {
        self.generation
    }

    /// Returns the index of this node.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.index
    }
}

// Lowering diagnostics include this label and both fields, including in nested errors.
impl fmt::Debug for NodeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("NodeID")
            .field("generation", &self.generation)
            .field("index", &self.index)
            .finish()
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "NodeID({}, {})", self.index, self.generation)
    }
}

impl process::Termination for NodeId {
    fn report(self) -> process::ExitCode {
        process::ExitCode::SUCCESS
    }
}

// Generate get_as() method implementation using macro
for_each_node_variant!(impl_get_as_for_anynode);

/// A trait for AST nodes that can be stored in the arena.
pub trait AstNode: fmt::Display {
    /// Returns the children of this node.
    fn children(&self) -> Vec<NodeId> {
        vec![]
    }

    /// Returns the kind of this node.
    fn kind(&self) -> NodeKind;
}

// Generate AstNode trait implementation using macro
for_each_node_variant!(impl_astnode_for_anynode);

// Generate Display trait implementation using macro
for_each_node_variant!(impl_display_for_anynode);

/// High-level node categorization for quick filtering
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Declaration, // Class, function, type, variable declarations
    Expression,  // All expressions
    Identifier,  // All identifier types
    Module,      // Top-level construct
    Pattern,     // Match patterns
    Statement,   // All statements
    Type,        // Type annotations
}

/// The node structure that contains common metadata and node-specific data
#[derive(Debug, Clone)]
pub struct Node {
    /// Node-specific data
    pub data: AnyNode,
    /// The kind of node
    pub kind: NodeKind,
    /// Parent node reference
    pub parent: Option<NodeId>,
    /// Source code span
    pub span: Span,
}
