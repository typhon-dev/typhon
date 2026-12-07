//! Semantic analysis pipeline orchestration.

use typhon_ast::ast::AST;
use typhon_ast::nodes::NodeID;

use crate::context::AnalysisContext;
use crate::error::SemanticError;

/// Analyzes a module and returns a semantic context with collected symbols and resolved names.
///
/// This is a convenience function that creates a semantic context and performs
/// the complete semantic analysis pipeline:
///
/// 1. Symbol collection
/// 2. Name resolution
/// 3. Type checking
/// 4. Semantic validation
///
/// ## Errors
///
/// Returns semantic errors if any were encountered during analysis.
pub fn analyze_module(ast: &AST, module_id: NodeID) -> Result<AnalysisContext, Vec<SemanticError>> {
    let mut context = AnalysisContext::new();

    context.collect_symbols(ast, module_id)?;
    context.resolve_names(ast, module_id)?;
    context.check_types(ast, module_id)?;
    context.validate_semantics(ast, module_id)?;

    Ok(context)
}
