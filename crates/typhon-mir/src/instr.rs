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

/// MIR instruction
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "MIR instructions are grouped by operation family for readability"
)]
#[derive(Debug, Clone)]
pub enum MirInstr {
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

/// Unique identifier for a value in SSA form
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ValueId(pub u32);

impl fmt::Debug for ValueId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("ValueID").field(&self.0).finish()
    }
}
