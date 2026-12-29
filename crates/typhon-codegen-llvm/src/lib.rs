//! LLVM code generation for the Typhon programming language.
//!
//! This backend translates supported mid-level intermediate representation (MIR) to LLVM IR
//! or native object bytes. Linking requires a suitable entry point and compatible libraries.
//!
//! ## Architecture
//!
//! The code generation process follows these steps:
//!
//! 1. **Type Translation**: Convert MIR types to LLVM types
//! 2. **Object Layout Setup**: Declare Typhon object struct types in LLVM
//! 3. **Runtime Setup**: Declare runtime function signatures
//! 4. **Function Generation**: Translate MIR functions to LLVM IR
//! 5. **Module Finalization**: Verify the LLVM module
//! 6. **Output**: Print IR or emit an object file, optionally invoking the system linker
//!
//! ## Example
//!
//! ```rust,ignore
//! use std::path::Path;
//!
//! use typhon_codegen_llvm::compilation;
//! use typhon_codegen_llvm::target::Target;
//! use typhon_mir::module::MirModule;
//!
//! # fn example(mir_module: MirModule) -> Result<(), Box<dyn std::error::Error>> {
//! // Compile MIR module to object file
//! let object_data = compilation::compile_to_object_file(&mir_module, &Target::default())?;
//! # Ok(())
//! # }
//! ```

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod blocks;
pub mod compilation;
pub mod context;
pub mod error;
pub mod functions;
pub mod instructions;
pub mod object_layout;
pub mod runtime;
pub mod target;
pub mod types;
