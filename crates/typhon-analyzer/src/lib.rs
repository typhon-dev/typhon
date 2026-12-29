//! Semantic analysis for the Typhon programming language.
//!
//! This crate provides semantic analysis capabilities for the Typhon compiler, including:
//!
//! - Symbol table construction and management
//! - Name resolution across scopes
//! - Type checking and type inference
//! - Semantic validation and error reporting
//!
//! ## Architecture
//!
//! The semantic analysis phase consists of several key components:
//!
//! - **Symbol Management** ([`symbol`]): Manages symbols, scopes, and name resolution
//! - **Type System** ([`types`]): Type representation, checking, and inference
//! - **Error Handling** ([`error`]): Semantic error types and reporting
//! - **Context** ([`context`]): Main semantic analysis context
//!
//! ## Example
//!
//! ```rust,ignore
//! use typhon_analyzer::context::SemanticContext;
//! use typhon_ast::ast::Ast;
//! use std::sync::Arc;
//!
//! // Create AST from parsing...
//! let ast = Ast::new();
//! let mut context = SemanticContext::new(Arc::new(ast));
//!
//! // Perform semantic analysis
//! if let Err(errors) = context.analyze(root_node) {
//!     for error in errors {
//!         eprintln!("Semantic error: {}", error);
//!     }
//! }
//! ```

pub mod analysis;
pub mod context;
pub mod error;
pub mod name_resolver;
pub mod semantic_validator;
pub mod symbol;
pub mod symbol_collector;
pub mod type_checker;
pub mod types;
pub mod visitors;

#[cfg(test)]
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rstest, rustc_hash, thiserror, typhon_ast, typhon_source];
