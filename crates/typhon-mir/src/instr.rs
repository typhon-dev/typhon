//! MIR Instructions
//!
//! This module defines the instruction set for Typhon's Mid-level Intermediate Representation.
//! Instructions operate on SSA values and represent all operations in the MIR.

use std::fmt;

use crate::types::{MirType, TypeId};

/// Binary operation kinds
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "binary operators are grouped by operation family for readability"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOpKind {
    // Arithmetic
    Add,
    Div,
    FloorDiv,
    Mod,
    Mul,
    Pow,
    Sub,

    // Comparison
    Eq,
    Ge,
    Gt,
    Le,
    Lt,
    Ne,

    // Logical
    And,
    Or,

    // Bitwise
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

/// Constant value
#[derive(Debug, Clone)]
pub enum MirConst {
    Bool(bool),
    Float(f64),
    Int(i64),
    None,
    Str(String),
}

/// An operation, independent of where its result is defined.
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "MIR instructions are grouped by operation family for readability"
)]
#[derive(Debug, Clone)]
pub enum MirOp {
    // ===== Memory Management =====
    /// Decrement reference count
    DecRef(ValueId),
    /// Increment reference count
    IncRef(ValueId),

    // ===== Object Operations =====
    /// Allocate new object
    AllocObject { size: usize, type_id: TypeId },
    /// Get item from container (`obj[key]`)
    GetItem { key: ValueId, object: ValueId, ty: MirType },
    /// Set item in container (`obj[key] = value`)
    SetItem { key: ValueId, object: ValueId, value: ValueId },

    // ===== Attribute Operations =====
    /// Get object attribute
    GetAttr { attr: String, object: ValueId, ty: MirType },
    /// Set object attribute
    SetAttr { attr: String, object: ValueId, value: ValueId },

    // ===== Function Calls =====
    /// Call function
    Call { args: Vec<ValueId>, callee: ValueId, ty: MirType },
    /// Call method
    MethodCall { args: Vec<ValueId>, method: String, object: ValueId, ty: MirType },

    // ===== Constants and Loads =====
    /// Constant value
    Const(MirConst),
    /// Load from local variable
    Load { local: LocalId, ty: MirType },
    /// Load from global variable
    LoadGlobal { name: String, ty: MirType },
    /// Store to local variable
    Store { local: LocalId, value: ValueId },
    /// Store to global variable
    StoreGlobal { name: String, value: ValueId },

    // ===== Arithmetic Operations =====
    /// Binary operation
    BinOp { lhs: ValueId, op: BinOpKind, rhs: ValueId, ty: MirType },
    /// Unary operation
    UnOp { op: UnOpKind, operand: ValueId, ty: MirType },

    // ===== Type Operations =====
    /// Cast to type (runtime check)
    Cast { target_ty: MirType, value: ValueId },
    /// Check if object is instance of type
    InstanceOf { object: ValueId, type_id: TypeId },

    // ===== Class Operations =====
    /// Get class attribute (for static methods/fields)
    GetClassAttr { attr: String, type_id: TypeId, ty: MirType },

    // ===== Closure Operations =====
    /// Create closure object
    CreateClosure { captures: Vec<ValueId>, function_name: String, ty: MirType },
    /// Get captured variable from closure environment
    GetCapture { closure: ValueId, index: usize, ty: MirType },
    /// Set captured variable in closure environment (for mutable captures)
    SetCapture { closure: ValueId, index: usize, value: ValueId },

    // ===== Phi Node (SSA) =====
    /// Phi node for SSA form
    Phi { incoming: Vec<(BasicBlockId, ValueId)>, ty: MirType },
}

impl MirOp {
    /// Visit the input values in operand order, including repeated uses and phi inputs.
    pub fn for_each_operand(&self, mut visit: impl FnMut(ValueId)) {
        match self {
            Self::AllocObject { .. }
            | Self::Const(_)
            | Self::GetClassAttr { .. }
            | Self::Load { .. }
            | Self::LoadGlobal { .. } => {}
            Self::DecRef(value)
            | Self::IncRef(value)
            | Self::Cast { value, .. }
            | Self::GetAttr { object: value, .. }
            | Self::GetCapture { closure: value, .. }
            | Self::InstanceOf { object: value, .. }
            | Self::Store { value, .. }
            | Self::StoreGlobal { value, .. }
            | Self::UnOp { operand: value, .. } => visit(*value),
            Self::BinOp { lhs, rhs, .. }
            | Self::GetItem { object: lhs, key: rhs, .. }
            | Self::SetAttr { object: lhs, value: rhs, .. }
            | Self::SetCapture { closure: lhs, value: rhs, .. } => {
                visit(*lhs);
                visit(*rhs);
            }
            Self::SetItem { object, key, value } => {
                visit(*object);
                visit(*key);
                visit(*value);
            }
            Self::Call { callee, args, .. } | Self::MethodCall { object: callee, args, .. } => {
                visit(*callee);
                args.iter().copied().for_each(visit);
            }
            Self::CreateClosure { captures, .. } => captures.iter().copied().for_each(visit),
            Self::Phi { incoming, .. } => incoming.iter().for_each(|&(_, value)| visit(value)),
        }
    }

    /// Whether this operation defines a result, independent of its side effects.
    /// Calls returning `None` produce a value; calls returning `Void` do not.
    #[must_use]
    pub const fn produces_value(&self) -> bool {
        match self {
            Self::Call { ty, .. } | Self::MethodCall { ty, .. } => !matches!(ty, MirType::Void),
            Self::DecRef(_)
            | Self::IncRef(_)
            | Self::SetAttr { .. }
            | Self::SetCapture { .. }
            | Self::SetItem { .. }
            | Self::Store { .. }
            | Self::StoreGlobal { .. } => false,
            Self::AllocObject { .. }
            | Self::BinOp { .. }
            | Self::Cast { .. }
            | Self::Const(_)
            | Self::CreateClosure { .. }
            | Self::GetAttr { .. }
            | Self::GetCapture { .. }
            | Self::GetClassAttr { .. }
            | Self::GetItem { .. }
            | Self::InstanceOf { .. }
            | Self::Load { .. }
            | Self::LoadGlobal { .. }
            | Self::Phi { .. }
            | Self::UnOp { .. } => true,
        }
    }
}

/// Terminator instruction (ends a basic block)
#[derive(Debug, Clone)]
pub enum Terminator {
    /// Unconditional branch
    Branch(BasicBlockId),
    /// Conditional branch
    CondBranch { condition: ValueId, else_block: BasicBlockId, then_block: BasicBlockId },
    /// Invoke function with exception handling
    Invoke {
        args: Vec<ValueId>,
        callee: ValueId,
        normal: BasicBlockId,
        ty: MirType,
        unwind: BasicBlockId,
    },
    /// Raise exception
    Raise(ValueId),
    /// Return from function
    Return(Option<ValueId>),
    /// Unreachable code
    Unreachable,
}

impl Terminator {
    /// Visit values used by this terminator, excluding control-flow targets.
    pub fn for_each_operand(&self, mut visit: impl FnMut(ValueId)) {
        match self {
            Self::Branch(_) | Self::Return(None) | Self::Unreachable => {}
            Self::CondBranch { condition: value, .. }
            | Self::Raise(value)
            | Self::Return(Some(value)) => visit(*value),
            Self::Invoke { callee, args, .. } => {
                visit(*callee);
                args.iter().copied().for_each(visit);
            }
        }
    }

    /// Visit outgoing edges directly, even when cached CFG metadata is absent.
    pub fn for_each_successor(&self, mut visit: impl FnMut(BasicBlockId)) {
        match self {
            Self::Branch(target) => visit(*target),
            Self::CondBranch { then_block, else_block, .. }
            | Self::Invoke { normal: then_block, unwind: else_block, .. } => {
                visit(*then_block);
                visit(*else_block);
            }
            Self::Raise(_) | Self::Return(_) | Self::Unreachable => {}
        }
    }
}

/// Unary operation kinds
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOpKind {
    /// Bitwise not (~x)
    BitNot,
    /// Negation (-x)
    Neg,
    /// Logical not (not x)
    Not,
}

// Diagnostics include these labels both directly and inside instructions and block lists.
/// Unique identifier for a basic block
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct BasicBlockId(pub u32);

impl fmt::Debug for BasicBlockId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("BasicBlockID").field(&self.0).finish()
    }
}

/// Unique identifier for a local variable
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalId(pub u32);

impl fmt::Debug for LocalId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("LocalID").field(&self.0).finish()
    }
}

/// An operation and its optional function-local result. Moving the instruction preserves its ID.
#[derive(Debug, Clone)]
pub struct MirInstr {
    op: MirOp,
    result: Option<ValueId>,
}

impl MirInstr {
    /// Construct an instruction that defines no result.
    ///
    /// ## Panics
    ///
    /// Panics if the operation requires a result ID.
    #[must_use]
    pub const fn effect(op: MirOp) -> Self {
        assert!(!op.produces_value(), "value-producing operation requires a result ID");

        Self { op, result: None }
    }

    /// Bind a value-producing operation to its function-local ID.
    ///
    /// ## Panics
    ///
    /// Panics if the operation cannot produce a result.
    #[must_use]
    pub const fn value(id: ValueId, op: MirOp) -> Self {
        assert!(op.produces_value(), "effect cannot define a result ID");

        Self { op, result: Some(id) }
    }

    /// The operation executed at this point in the block.
    #[must_use]
    pub const fn op(&self) -> &MirOp {
        &self.op
    }

    /// The value defined here, if any. This is not an instruction index.
    #[must_use]
    pub const fn result(&self) -> Option<ValueId> {
        self.result
    }
}

/// Unique identifier for a value in SSA form
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ValueId(pub u32);

impl fmt::Debug for ValueId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("ValueID").field(&self.0).finish()
    }
}
