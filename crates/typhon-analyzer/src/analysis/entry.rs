//! Opt-in validation for standalone executables.

use typhon_ast::ast::Ast;
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, AstNode, NodeId};
use typhon_source::types::Span;

use crate::context::AnalysisContext;
use crate::error::SemanticError;
use crate::types::Type;

fn invalid(span: Span, message: &str) -> SemanticError {
    SemanticError::InvalidEntry { message: message.to_owned(), span }
}

fn validate_body(ast: &Ast, body: &[NodeId], declaration: Span) -> Result<(), SemanticError> {
    let mut pending = body.to_vec();

    while let Some(id) = pending.pop() {
        let Some(node) = ast.get_node(id) else { continue };

        match &node.data {
            AnyNode::YieldExpr(_) | AnyNode::YieldFromExpr(_) => {
                return Err(invalid(declaration, "main cannot be a generator"));
            }
            // An unconditional break can remove the backedge. MIR alone cannot identify
            // every loop or recover a while-else suite that was not lowered.
            AnyNode::WhileStmt(_) => {
                return Err(invalid(node.span, "native builds do not yet support while loops"));
            }
            // Nested declarations are not part of the entry's executable body.
            AnyNode::FunctionDecl(_)
            | AnyNode::AsyncFunctionDecl(_)
            | AnyNode::LambdaExpr(_)
            | AnyNode::ClassDecl(_) => {}
            other => pending.extend(other.children()),
        }
    }

    Ok(())
}

/// Selects the local `main` declaration after [`super::analyze_module`] succeeds.
///
/// Only executable requests require this step. Standalone modules cannot run
/// initialization code, including decorators and parameter defaults on helpers.
///
/// ## Errors
///
/// Returns a semantic error for unsupported module statements or a missing,
/// ambiguous or invalid `main` declaration. Native builds currently require a
/// concrete `int` or `None` return annotation and reject `while` before lowering.
pub fn validate_entry(
    ast: &Ast,
    module_id: NodeId,
    context: &AnalysisContext,
) -> Result<NodeId, SemanticError> {
    let module_span = ast.get_node(module_id).map_or_else(Span::default, |node| node.span);
    let module =
        ast.get_as::<Module>(module_id).map_err(|_| invalid(module_span, "expected a module"))?;

    if matches!(ast.resolve(module.name), Some("__main__" | "__init__")) {
        return Err(invalid(
            module_span,
            "expected an explicit ordinary .ty file, not a package entry or initializer",
        ));
    }

    let mut entry = None;

    for &id in &module.statements {
        let node =
            ast.get_node(id).ok_or_else(|| invalid(module_span, "missing module statement"))?;
        let span = node.span;
        let AnyNode::FunctionDecl(function) = &node.data else {
            return Err(invalid(
                span,
                "only synchronous function declarations are supported at module level; do not call main() explicitly",
            ));
        };

        if function.is_async {
            return Err(invalid(span, "standalone functions must be synchronous"));
        }

        if !function.decorators.is_empty() {
            return Err(invalid(
                span,
                "function decorators require unsupported module initialization",
            ));
        }

        for &parameter in &function.parameters {
            let parameter = ast
                .get_as::<ParameterIdent>(parameter)
                .map_err(|_| invalid(span, "unsupported function parameter"))?;

            if parameter.default_value.is_some() {
                return Err(invalid(
                    span,
                    "parameter defaults require unsupported module initialization",
                ));
            }
        }

        if ast.resolve(function.name) != Some("main") {
            continue;
        }

        if entry.is_some() {
            return Err(invalid(span, "duplicate top-level main declaration"));
        }

        if !function.parameters.is_empty() {
            return Err(invalid(span, "main must have no parameters"));
        }

        let result = function
            .return_type
            .and_then(|annotation| context.type_env.get_node_type(annotation))
            .and_then(|ty| context.type_env.get_type(ty));

        match result {
            Some(Type::Int | Type::None) => {}
            Some(ty @ (Type::Union(_) | Type::Optional(_)))
                if ty.is_assignable_to(&Type::Union(vec![Type::Int, Type::None])) =>
            {
                return Err(invalid(
                    span,
                    "native builds do not yet support a union return type for main; declare int or None",
                ));
            }
            _ => return Err(invalid(span, "main must declare a return type of int or None")),
        }

        validate_body(ast, &function.body, span)?;

        entry = Some(id);
    }

    entry.ok_or_else(|| {
        invalid(module_span, "expected a local top-level main() returning int or None")
    })
}
