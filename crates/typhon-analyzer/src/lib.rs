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
//! ```rust
//! use typhon_analyzer::context::AnalysisContext;
//! use typhon_ast::ast::Ast;
//! use typhon_ast::modules::Module;
//! use typhon_ast::node::{AnyNode, NodeKind};
//! use typhon_source::types::Span;
//!
//! let mut ast = Ast::new();
//! let name = ast.intern("main");
//! let node = AnyNode::Module(Module::new(name, vec![]));
//! let root = ast.alloc_node(NodeKind::Module, node, Span::new(0, 0));
//!
//! let mut context = AnalysisContext::new();
//! context.collect_symbols(&ast, root).unwrap();
//! context.resolve_names(&ast, root).unwrap();
//! context.check_types(&ast, root).unwrap();
//! context.validate_semantics(&ast, root).unwrap();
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
