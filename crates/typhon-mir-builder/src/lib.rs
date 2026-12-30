//! AST to MIR lowering for the Typhon compiler.
//!
//! [`context::LoweringContext`] lowers supported syntax from an abstract syntax tree (AST)
//! into mid-level intermediate representation (MIR). It emits loads and stores for locals;
//! it does not perform static single assignment (SSA) conversion or optimization.
//!
//! ## Semantic analysis
//!
//! Use [`context::LoweringContext::new_with_semantics`] to provide an existing analysis context
//! for type queries and symbol lookup. [`context::LoweringContext::new`] works without one for
//! isolated lowering. The compiler runs the analyzer before constructing the semantic context.
//!
//! ## Example
//!
//! Lower a function declaration from the supplied AST, using analysis results when available:
//!
//! ```rust,no_run
//! use typhon_analyzer::context::AnalysisContext;
//! use typhon_ast::ast::Ast;
//! use typhon_ast::node::NodeId;
//! use typhon_mir::module::MirModule;
//! use typhon_mir_builder::context::LoweringContext;
//! use typhon_mir_builder::error::LoweringResult;
//!
//! fn lower(
//!     ast: &Ast,
//!     function: NodeId,
//!     analysis: Option<&AnalysisContext>,
//! ) -> LoweringResult<MirModule> {
//!     let name = "example".to_string();
//!     let mut context = match analysis {
//!         Some(results) => LoweringContext::new_with_semantics(ast, name, results),
//!         None => LoweringContext::new(ast, name),
//!     };
//!
//!     context.lower_function(function)?;
//!
//!     Ok(context.build())
//! }
//! ```

pub mod closure;
pub mod context;
pub mod declarations;
pub mod error;
pub mod expressions;
pub mod lower;
pub mod statements;
pub mod symbol_resolution;
pub mod type_mapping;

mod modules;

#[cfg(test)]
mod fixtures;
