//! Mid-level Intermediate Representation (MIR) for the Typhon compiler.
//!
//! MIR represents typed operations and explicit control flow for optimization and code generation.
//!
//! ## Overview
//!
//! The MIR consists of:
//!
//! - **Types** ([`MIRType`](types::MIRType)): A type system representing Typhon types
//! - **Instructions** ([`MIRInstr`](instr::MIRInstr)): Operations on values (arithmetic, memory,
//!   calls)
//! - **Basic Blocks** ([`BasicBlock`](block::BasicBlock)): Single-entry, single-exit code blocks
//! - **Functions** ([`MIRFunction`](function::MIRFunction)): Complete function definitions
//! - **Modules** ([`MIRModule`](module::MIRModule)): Compilation units
//!
//! ## SSA Form
//!
//! [`builder::FunctionBuilder`] assigns each instruction a fresh [`instr::ValueID`].
//! Multiple stores can still target the same [`instr::LocalID`]. A function can contain
//! [`instr::MIRInstr::Phi`] instructions without satisfying static single assignment (SSA).
//!
//! ## Builder API
//!
//! Return the value produced by a constant instruction in the entry block:
//!
//! ```rust
//! use typhon_mir::builder::FunctionBuilder;
//! use typhon_mir::instr::{MIRConst, MIRInstr, Terminator};
//! use typhon_mir::types::MIRType;
//!
//! let mut builder = FunctionBuilder::new("answer".to_string(), vec![], MIRType::Int);
//! let entry = builder.create_block();
//!
//! builder.switch_to_block(entry);
//!
//! let value = builder.add_instruction(MIRInstr::Const(MIRConst::Int(42)));
//!
//! builder.set_terminator(Terminator::Return(Some(value)));
//!
//! let function = builder.build();
//!
//! assert_eq!(function.blocks[0].id, entry);
//! assert!(matches!(function.blocks[0].terminator, Terminator::Return(Some(id)) if id == value));
//! ```

pub mod block;
pub mod builder;
pub mod function;
pub mod instr;
pub mod module;
pub mod pretty;
pub mod types;
