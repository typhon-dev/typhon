//! Type checking and inference visitor.
//!
//! This visitor performs the third pass of semantic analysis by:
//! - Inferring types for expressions bottom-up
//! - Checking type compatibility for statements and declarations
//! - Generating and solving type constraints
//! - Validating operators, function calls, and assignments
//! - Detecting type errors

use rustc_hash::FxHashMap;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::{FunctionDecl, VariableDecl};
use typhon_ast::expressions::{
    ArgumentExpr,
    AttributeExpr,
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    GroupingExpr,
    LiteralExpr,
    LiteralValue,
    StarredExpr,
    UnaryOpExpr,
    UnaryOpKind,
    VariableExpr,
};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::modules::Module;
use typhon_ast::node::{NodeId, NodeKind};
use typhon_ast::statements::{AnnotatedAssignmentStmt, AssignmentStmt, ForStmt, ReturnStmt};
use typhon_ast::visitor::AstVisitor;
use typhon_source::types::Span;

use super::selection::Outcomes;
use crate::error::SemanticError;
use crate::symbol::SymbolTable;
use crate::types::{ConstraintSolver, Type, TypeEnvironment, TypeId};

/// Visitor that performs type checking and inference.
///
/// This visitor implements the third phase of semantic analysis by:
/// - Inferring expression types bottom-up
/// - Checking statement and declaration types
/// - Generating constraints for type variables
/// - Validating operators, calls, and assignments
#[derive(Debug)]
pub struct TypeChecker<'ast> {
    /// Reference to the AST being analyzed
    pub(super) ast: &'ast Ast,
    /// Constraint solver for type inference
    constraint_solver: ConstraintSolver,
    /// Current function return type (for checking return statements)
    pub(super) current_function_return_type: Option<TypeId>,
    /// Collected errors during traversal
    pub(super) errors: Vec<SemanticError>,
    /// Possible selected types on each truth path of a logical subexpression.
    outcomes: FxHashMap<NodeId, Outcomes>,
    /// The symbol table for looking up variable declarations
    pub(super) symbol_table: &'ast mut SymbolTable,
    /// The type environment for storing inferred types
    pub(super) type_env: &'ast mut TypeEnvironment,
}

impl<'ast> TypeChecker<'ast> {
    /// Creates a new type checker visitor.
    #[must_use]
    pub fn new(
        ast: &'ast Ast,
        type_env: &'ast mut TypeEnvironment,
        symbol_table: &'ast mut SymbolTable,
    ) -> Self {
        Self {
            ast,
            constraint_solver: ConstraintSolver::new(),
            current_function_return_type: None,
            errors: vec![],
            outcomes: FxHashMap::default(),
            symbol_table,
            type_env,
        }
    }

    /// Look through a fresh assignment target to the original local binding.
    pub(super) fn binding_type(&self, target_id: NodeId) -> Option<TypeId> {
        let target = self.ast.get_as::<VariableExpr>(target_id).ok()?;
        let name = self.ast.resolve(target.name)?;
        let scope = self.symbol_table.get_scope(self.symbol_table.current_scope()?)?;

        self.type_env.get_node_type(scope.get_symbol(name)?.definition_node)
    }

    /// Checks types in a module, returning any errors found.
    ///
    /// ## Errors
    ///
    /// Returns collected semantic errors if any were found during type checking.
    pub fn check(mut self, module_id: NodeId) -> Result<(), Vec<SemanticError>> {
        // Visit the module to check all types
        self.visit_any(module_id);

        // Solve collected constraints
        if let Err(constraint_errors) = self.constraint_solver.solve(self.type_env) {
            self.errors.extend(constraint_errors);
        }

        // Return errors if any were collected
        if !self.errors.is_empty() {
            return Err(self.errors);
        }

        Ok(())
    }

    /// Checks that an assignment is type-correct.
    pub(super) fn check_assignment(
        &mut self,
        target_id: NodeId,
        value_id: NodeId,
    ) -> Result<(), SemanticError> {
        let value = self.infer_expr_type(value_id)?;
        let declared =
            self.type_env.get_node_type(target_id).or_else(|| self.binding_type(target_id));

        if let Some(expected) = declared {
            self.check_assignment_type(target_id, expected, value)?;
        } else {
            self.type_env.set_node_type(target_id, value);
        }

        Ok(())
    }

    pub(super) fn check_assignment_type(
        &self,
        location: NodeId,
        expected: TypeId,
        found: TypeId,
    ) -> Result<(), SemanticError> {
        let expected = self.type_env.get_type(expected).unwrap_or(&Type::Any);
        let found = self.type_env.get_type(found).unwrap_or(&Type::Any);

        if found.is_assignable_to(expected) {
            return Ok(());
        }

        let span = self.ast.get_node(location).map_or_else(Span::default, |node| node.span);

        Err(SemanticError::TypeMismatch {
            expected: Box::new(expected.clone()),
            found: Box::new(found.clone()),
            span,
        })
    }

    fn check_keyword_argument_modes(
        &self,
        call: &CallExpr,
        parameters: &[NodeId],
    ) -> Result<(), SemanticError> {
        let captures_keywords = parameters
            .iter()
            .any(|&id| self.ast.get_as::<ParameterIdent>(id).is_ok_and(|param| param.var_keyword));

        for &keyword_id in &call.keywords {
            // Mapping keys are unknown here; only explicit names can be bound statically.
            if self.ast.get_as::<StarredExpr>(keyword_id).is_ok() {
                continue;
            }

            let keyword = self.ast.get_as::<ArgumentExpr>(keyword_id).map_err(|_| {
                SemanticError::InvalidScope {
                    message: "Expected keyword argument node".to_string(),
                    span: Span::default(),
                }
            })?;
            let Some(keyword_name) = self.ast.resolve(keyword.name) else {
                continue;
            };
            let Some((param_id, param)) = parameters
                .iter()
                .filter_map(|&id| Some((id, self.ast.get_as::<ParameterIdent>(id).ok()?)))
                .find(|(_, param)| self.ast.resolve(param.name) == Some(keyword_name))
            else {
                continue;
            };

            if param.positional_only && !captures_keywords {
                let span =
                    self.ast.get_node(keyword_id).map_or_else(Span::default, |node| node.span);

                return Err(SemanticError::ArgumentError {
                    message: format!("Parameter '{keyword_name}' is positional-only"),
                    span,
                });
            }

            if !param.positional_only && !param.var_keyword && !param.var_positional {
                self.check_primitive_argument(param_id, keyword.value)?;
            }
        }

        Ok(())
    }

    fn check_positional_argument_modes(
        &self,
        call: &CallExpr,
        parameters: &[NodeId],
    ) -> Result<(), SemanticError> {
        for (index, &arg_id) in call.args.iter().enumerate() {
            // An expansion is not one positional value. Its cardinality is unknown here,
            // so only the fixed prefix can be checked; keyword checks still run separately.
            if self.ast.get_as::<StarredExpr>(arg_id).is_ok() {
                break;
            }

            let Some(&param_id) = parameters.get(index) else {
                continue;
            };
            let Ok(param) = self.ast.get_as::<ParameterIdent>(param_id) else {
                continue;
            };

            // Remaining positional arguments belong to *args, not later keyword-only parameters.
            if param.var_positional {
                break;
            }

            if param.keyword_only {
                let param_name = self.ast.resolve(param.name).unwrap_or("<unknown>");
                let span = self.ast.get_node(arg_id).map_or_else(Span::default, |node| node.span);

                return Err(SemanticError::ArgumentError {
                    message: format!("Parameter '{param_name}' is keyword-only"),
                    span,
                });
            }

            if !param.var_keyword {
                self.check_primitive_argument(param_id, arg_id)?;
            }
        }

        Ok(())
    }

    /// Compare only known primitive types at an already identified parameter position.
    fn check_primitive_argument(
        &self,
        parameter: NodeId,
        value: NodeId,
    ) -> Result<(), SemanticError> {
        let primitive = |id| {
            let ty = self.type_env.get_type(self.type_env.get_node_type(id)?)?;

            ty.is_primitive_or_union().then_some(ty)
        };
        let (Some(expected), Some(found)) = (primitive(parameter), primitive(value)) else {
            return Ok(());
        };

        if !found.is_assignable_to(expected) {
            let span = self.ast.get_node(value).map_or_else(Span::default, |node| node.span);

            return Err(SemanticError::TypeMismatch {
                expected: Box::new(expected.clone()),
                found: Box::new(found.clone()),
                span,
            });
        }

        Ok(())
    }

    fn check_user_function_call(&self, call: &CallExpr) -> Result<Option<TypeId>, SemanticError> {
        let Ok(function_expr) = self.ast.get_as::<VariableExpr>(call.func) else {
            return Ok(None);
        };
        let Some(function_name) = self.ast.resolve(function_expr.name) else {
            return Ok(None);
        };
        let Some(symbol) = self.symbol_table.lookup_in_scope_chain(function_name) else {
            return Ok(None);
        };
        let Ok(function_decl) = self.ast.get_as::<FunctionDecl>(symbol.definition_node) else {
            return Ok(None);
        };

        self.check_positional_argument_modes(call, &function_decl.parameters)?;

        self.check_keyword_argument_modes(call, &function_decl.parameters)?;

        Ok(function_decl.return_type.and_then(|id| self.type_env.get_node_type(id)))
    }

    /// Infers the type of an attribute access.
    fn infer_attribute_type(
        &mut self,
        attr_id: NodeId,
        attr: &AttributeExpr,
    ) -> Result<TypeId, SemanticError> {
        // Infer base type
        let base_type_id = self.infer_expr_type(attr.value)?;
        let base_type = self.type_env.get_type(base_type_id).cloned().unwrap_or(Type::Any);
        let name = self.ast.resolve(attr.name).unwrap_or("<unknown>");

        // Look up attribute type (try attribute first, then method)
        let attr_type = base_type.get_attribute(name).or_else(|| base_type.get_method(name));

        // If neither attribute nor method exists and type is not Any, error
        if attr_type.is_none() && !matches!(base_type, Type::Any) {
            let span = self.ast.get_node(attr_id).map_or_else(Span::default, |node| node.span);

            return Err(SemanticError::AttributeError {
                type_name: format!("{base_type}"),
                attribute: name.to_string(),
                span,
            });
        }

        Ok(self.type_env.add_type(attr_type.unwrap_or(Type::Any)))
    }

    /// Infers the type of a binary operation.
    fn infer_binary_op_type(
        &mut self,
        node_id: NodeId,
        span: Span,
        binary_op: &BinaryOpExpr,
    ) -> Result<TypeId, SemanticError> {
        // Runtime short-circuiting must not suppress static errors on either side.
        let left_type_id = match self.infer_expr_type(binary_op.left) {
            Err(error) if matches!(binary_op.op, BinaryOpKind::And | BinaryOpKind::Or) => {
                if let Err(right_error) = self.infer_expr_type(binary_op.right) {
                    self.errors.push(error);

                    return Err(right_error);
                }

                return Err(error);
            }
            result => result?,
        };
        let right_type_id = self.infer_expr_type(binary_op.right)?;
        let left_type = self.type_env.get_type(left_type_id).cloned().unwrap_or(Type::Any);
        let right_type = self.type_env.get_type(right_type_id).cloned().unwrap_or(Type::Any);

        // Determine result type based on operator and operand types
        let result_type = match binary_op.op {
            // Arithmetic operators
            BinaryOpKind::Add
            | BinaryOpKind::Sub
            | BinaryOpKind::Mul
            | BinaryOpKind::Div
            | BinaryOpKind::FloorDiv
            | BinaryOpKind::Mod
            | BinaryOpKind::Pow => {
                Self::infer_arithmetic_type(&left_type, &right_type, binary_op.op).ok_or_else(
                    || SemanticError::InvalidOperator {
                        operator: format!("{:?}", binary_op.op),
                        left_type: Box::new(left_type),
                        right_type: Box::new(right_type),
                        span,
                    },
                )?
            }

            // Comparisons always return Bool
            BinaryOpKind::Eq
            | BinaryOpKind::NotEq
            | BinaryOpKind::Lt
            | BinaryOpKind::LtEq
            | BinaryOpKind::Gt
            | BinaryOpKind::GtEq
            | BinaryOpKind::Is
            | BinaryOpKind::IsNot
            | BinaryOpKind::In
            | BinaryOpKind::NotIn => Type::Bool,
            BinaryOpKind::And | BinaryOpKind::Or => {
                let left = Outcomes::operand(self.ast, &self.outcomes, binary_op.left, left_type);
                let right =
                    Outcomes::operand(self.ast, &self.outcomes, binary_op.right, right_type);
                let selected = left.select(binary_op.op, right);
                let ty = selected.ty.clone();

                drop(self.outcomes.insert(node_id, selected));

                ty
            }

            // Bitwise operators return Int
            BinaryOpKind::BitAnd
            | BinaryOpKind::BitOr
            | BinaryOpKind::BitXor
            | BinaryOpKind::LShift
            | BinaryOpKind::RShift => {
                if !matches!(left_type, Type::Int) || !matches!(right_type, Type::Int) {
                    return Err(SemanticError::InvalidOperator {
                        operator: format!("{:?}", binary_op.op),
                        left_type: Box::new(left_type),
                        right_type: Box::new(right_type),
                        span,
                    });
                }

                Type::Int
            }

            // Matrix multiplication
            BinaryOpKind::MatMul => {
                // For now, default to Any for matrix operations
                Type::Any
            }
        };

        Ok(self.type_env.add_type(result_type))
    }

    /// Infers the type of a function call.
    fn infer_call_type(&mut self, call: &CallExpr) -> Result<TypeId, SemanticError> {
        // Check if this is a method call (AttributeExpr)
        if let Ok(attr_expr) = self.ast.get_as::<AttributeExpr>(call.func) {
            // Infer base type
            let base_type_id = self.infer_expr_type(attr_expr.value)?;
            let base_type = self.type_env.get_type(base_type_id).cloned().unwrap_or(Type::Any);
            let name = self.ast.resolve(attr_expr.name).unwrap_or("<unknown>");

            // Check if method exists
            let method_exists = base_type.get_method(name).is_some();

            if !method_exists && !matches!(base_type, Type::Any) {
                let span =
                    self.ast.get_node(call.func).map_or_else(Span::default, |node| node.span);

                return Err(SemanticError::AttributeError {
                    type_name: format!("{base_type}"),
                    attribute: name.to_string(),
                    span,
                });
            }
        }

        // Infer function type
        let func_type_id = self.infer_expr_type(call.func)?;
        let func_type = self.type_env.get_type(func_type_id).cloned().unwrap_or(Type::Any);

        // Check expressions independently of whether the call can be statically bound.
        for &arg_id in &call.args {
            let value = self.ast.get_as::<StarredExpr>(arg_id).map_or(arg_id, |arg| arg.value);

            self.infer_expr_type(value)?;
        }

        for &keyword_id in &call.keywords {
            if let Ok(keyword) = self.ast.get_as::<ArgumentExpr>(keyword_id) {
                self.infer_expr_type(keyword.value)?;
            } else if let Ok(mapping) = self.ast.get_as::<StarredExpr>(keyword_id) {
                self.infer_expr_type(mapping.value)?;
            }
        }

        if let Some(return_type) = self.check_user_function_call(call)? {
            return Ok(return_type);
        }

        // Extract return type if function type is known
        let return_type = match func_type {
            Type::Function { return_type, .. } => *return_type,
            // TODO: Report error for non-callable types (except Any)
            Type::Any
            | Type::Bool
            | Type::Bytes
            | Type::Class { .. }
            | Type::Dict(_, _)
            | Type::Float
            | Type::Int
            | Type::List(_)
            | Type::Never
            | Type::None
            | Type::Optional(_)
            | Type::Set(_)
            | Type::Str
            | Type::Tuple(_)
            | Type::Variable(_)
            | Type::Union(_) => Type::Any,
        };

        Ok(self.type_env.add_type(return_type))
    }

    /// Infers the type of an expression, returning its type ID.
    pub(super) fn infer_expr_type(&mut self, expr_id: NodeId) -> Result<TypeId, SemanticError> {
        // Check if type is already inferred
        if let Some(type_id) = self.type_env.get_node_type(expr_id) {
            return Ok(type_id);
        }

        // Get the node
        let node = self.ast.get_node(expr_id).ok_or_else(|| SemanticError::InvalidScope {
            message: format!("Expression node {expr_id} not found"),
            span: Span::default(),
        })?;

        // Infer type based on expression kind
        let type_id = match node.kind {
            NodeKind::Expression => {
                // Try specific expression types
                if let Ok(literal) = self.ast.get_as::<LiteralExpr>(expr_id) {
                    self.infer_literal_type(literal)
                } else if let Ok(group) = self.ast.get_as::<GroupingExpr>(expr_id) {
                    self.infer_expr_type(group.expression)?
                } else if let Ok(var_expr) = self.ast.get_as::<VariableExpr>(expr_id) {
                    self.infer_variable_type(*var_expr)
                } else if let Ok(binary_op) = self.ast.get_as::<BinaryOpExpr>(expr_id) {
                    self.infer_binary_op_type(expr_id, node.span, binary_op)?
                } else if let Ok(unary_op) = self.ast.get_as::<UnaryOpExpr>(expr_id) {
                    self.infer_unary_op_type(unary_op)?
                } else if let Ok(call) = self.ast.get_as::<CallExpr>(expr_id) {
                    self.infer_call_type(call)?
                } else if let Ok(attr) = self.ast.get_as::<AttributeExpr>(expr_id) {
                    self.infer_attribute_type(expr_id, attr)?
                } else {
                    // Default to Any for unknown expression types
                    self.type_env.add_type(Type::Any)
                }
            }
            _ => {
                // Non-expression nodes default to Any
                self.type_env.add_type(Type::Any)
            }
        };

        // Store the inferred type
        self.type_env.set_node_type(expr_id, type_id);

        Ok(type_id)
    }

    /// Infers the type of a literal expression.
    fn infer_literal_type(&mut self, literal: &LiteralExpr) -> TypeId {
        let ty = match &literal.kind {
            LiteralValue::Bool(_) => Type::Bool,
            LiteralValue::Bytes(_) => Type::Bytes,
            LiteralValue::Ellipsis => Type::Any, // Ellipsis is special
            LiteralValue::Float(_) => Type::Float,
            LiteralValue::Int(_) => Type::Int,
            LiteralValue::None => Type::None,
            LiteralValue::String(_) => Type::Str,
        };

        self.type_env.add_type(ty)
    }

    /// Infers the type of a unary operation.
    fn infer_unary_op_type(&mut self, unary_op: &UnaryOpExpr) -> Result<TypeId, SemanticError> {
        // Infer operand type
        let operand_type_id = self.infer_expr_type(unary_op.operand)?;
        let operand_type = self.type_env.get_type(operand_type_id).cloned().unwrap_or(Type::Any);

        // Determine result type based on operator
        let result_type = match unary_op.op {
            UnaryOpKind::Pos | UnaryOpKind::Neg => {
                // +x or -x: must be numeric, returns same type
                if operand_type.is_numeric() { operand_type } else { Type::Any }
            }
            UnaryOpKind::Not => {
                // not x: always returns bool
                Type::Bool
            }
            UnaryOpKind::BitNot => {
                // ~x: must be Int, returns Int
                if matches!(operand_type, Type::Int) { Type::Int } else { Type::Any }
            }
        };

        Ok(self.type_env.add_type(result_type))
    }

    /// Infers the type of a variable expression by looking it up in the symbol table and type
    /// environment.
    fn infer_variable_type(&mut self, var_expr: VariableExpr) -> TypeId {
        let name = self.ast.resolve(var_expr.name).unwrap_or("<unknown>");

        // Look up the variable's symbol in the symbol table
        if let Some(symbol) = self.symbol_table.lookup_in_scope_chain(name) {
            // Get the symbol's definition node
            let def_node_id = symbol.definition_node;

            // Look up the type for that declaration node
            if let Some(type_id) = self.type_env.get_node_type(def_node_id) {
                return type_id;
            }
        }

        // Default to Any if no type information found
        self.type_env.add_type(Type::Any)
    }

    /// Visits a node by its arena ID.
    pub(super) fn visit(&mut self, node_id: NodeId) -> Option<()> {
        self.visit_any(node_id)
    }

    /// Infers the result type of an arithmetic operation.
    fn infer_arithmetic_type(left: &Type, right: &Type, op: BinaryOpKind) -> Option<Type> {
        let result = match (left, right) {
            (Type::Int, Type::Int) => Type::Int,
            (Type::Float | Type::Int, Type::Float) | (Type::Float, Type::Int) => Type::Float,
            (Type::Str, Type::Str) if op == BinaryOpKind::Add => Type::Str,
            (Type::List(left_elem), Type::List(right_elem)) if op == BinaryOpKind::Add => {
                Type::List(Box::new(left_elem.unify(right_elem)))
            }
            (Type::Str, Type::Int) | (Type::Int, Type::Str) if op == BinaryOpKind::Mul => Type::Str,
            (Type::Str, _) if op == BinaryOpKind::Mod => Type::Str,
            // Reject known-invalid primitive combinations, not unknown overloads.
            (
                Type::Int | Type::Float | Type::Str | Type::None,
                Type::Int | Type::Float | Type::Str | Type::None,
            ) => return None,
            _ => Type::Any,
        };

        Some(result)
    }
}

impl AstVisitor for TypeChecker<'_> {
    type Output = ();

    fn ast(&self) -> &Ast {
        self.ast
    }

    fn visit_any(&mut self, node_id: NodeId) -> Option<Self::Output> {
        let node = self.ast.get_node(node_id)?;

        match node.kind {
            NodeKind::Module => self.visit_as::<Module>(node_id).ok(),
            NodeKind::Expression => {
                // Infer expression type
                if let Err(err) = self.infer_expr_type(node_id) {
                    self.errors.push(err);
                }

                Some(())
            }
            NodeKind::Statement => {
                if self
                    .visit_as::<AnnotatedAssignmentStmt>(node_id)
                    .or_else(|_| self.visit_as::<AssignmentStmt>(node_id))
                    .or_else(|_| self.visit_as::<ForStmt>(node_id))
                    .or_else(|_| self.visit_as::<ReturnStmt>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                self.visit_children(node_id).ok()?;

                Some(())
            }
            NodeKind::Declaration => {
                if self
                    .visit_as::<FunctionDecl>(node_id)
                    .or_else(|_| self.visit_as::<VariableDecl>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                self.visit_children(node_id).ok()?;

                Some(())
            }
            _ => {
                self.visit_children(node_id).ok()?;

                Some(())
            }
        }
    }
}
