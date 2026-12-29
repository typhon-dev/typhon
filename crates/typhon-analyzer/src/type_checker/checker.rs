//! Type checking and inference visitor.
//!
//! This visitor performs the third pass of semantic analysis by:
//! - Inferring types for expressions bottom-up
//! - Checking type compatibility for statements and declarations
//! - Generating and solving type constraints
//! - Validating operators, function calls, and assignments
//! - Detecting type errors

use typhon_ast::ast::AST;
use typhon_ast::declarations::{FunctionDecl, VariableDecl};
use typhon_ast::expressions::{
    ArgumentExpr,
    AttributeExpr,
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    LiteralExpr,
    LiteralValue,
    StarredExpr,
    UnaryOpExpr,
    UnaryOpKind,
    VariableExpr,
};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::modules::Module;
use typhon_ast::node::{NodeID, NodeKind};
use typhon_ast::statements::{AssignmentStmt, ForStmt, ReturnStmt};
use typhon_ast::visitor::ASTVisitor;
use typhon_source::types::Span;

use crate::error::SemanticError;
use crate::symbol::SymbolTable;
use crate::types::{ConstraintSolver, Type, TypeEnvironment, TypeID};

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
    pub(super) ast: &'ast AST,
    /// Constraint solver for type inference
    constraint_solver: ConstraintSolver,
    /// Current function return type (for checking return statements)
    pub(super) current_function_return_type: Option<TypeID>,
    /// Collected errors during traversal
    pub(super) errors: Vec<SemanticError>,
    /// The symbol table for looking up variable declarations
    pub(super) symbol_table: &'ast mut SymbolTable,
    /// The type environment for storing inferred types
    pub(super) type_env: &'ast mut TypeEnvironment,
}

impl<'ast> TypeChecker<'ast> {
    /// Creates a new type checker visitor.
    #[must_use]
    pub fn new(
        ast: &'ast AST,
        type_env: &'ast mut TypeEnvironment,
        symbol_table: &'ast mut SymbolTable,
    ) -> Self {
        Self {
            ast,
            constraint_solver: ConstraintSolver::new(),
            current_function_return_type: None,
            errors: Vec::new(),
            symbol_table,
            type_env,
        }
    }

    /// Checks types in a module, returning any errors found.
    ///
    /// ## Errors
    ///
    /// Returns collected semantic errors if any were found during type checking.
    pub fn check(mut self, module_id: NodeID) -> Result<(), Vec<SemanticError>> {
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
        target_id: NodeID,
        value_id: NodeID,
    ) -> Result<(), SemanticError> {
        // Infer value type
        let value_type_id = self.infer_expr_type(value_id)?;

        // Check if target has a declared type
        if let Some(target_type_id) = self.type_env.get_node_type(target_id) {
            let target_type = self.type_env.get_type(target_type_id).cloned().unwrap_or(Type::Any);
            let value_type = self.type_env.get_type(value_type_id).cloned().unwrap_or(Type::Any);

            // Check compatibility
            if !value_type.is_compatible_with(&target_type) {
                let span =
                    self.ast.get_node(target_id).map_or_else(Span::default, |node| node.span);

                return Err(SemanticError::TypeMismatch {
                    expected: Box::new(target_type),
                    found: Box::new(value_type),
                    span,
                });
            }
        } else {
            // No declared type, infer from value
            self.type_env.set_node_type(target_id, value_type_id);
        }

        Ok(())
    }

    fn check_keyword_argument_modes(
        &self,
        call: &CallExpr,
        parameters: &[NodeID],
    ) -> Result<(), SemanticError> {
        let captures_keywords = parameters
            .iter()
            .any(|&id| self.ast.get_as::<ParameterIdent>(id).is_ok_and(|param| param.var_keyword));

        for &keyword_id in &call.keywords {
            let keyword = self.ast.get_as::<ArgumentExpr>(keyword_id).map_err(|_| {
                SemanticError::InvalidScope {
                    message: "Expected keyword argument node".to_string(),
                    span: Span::default(),
                }
            })?;
            let Some(keyword_name) = self.ast.resolve(keyword.name) else {
                continue;
            };

            for &param_id in parameters {
                let Ok(param) = self.ast.get_as::<ParameterIdent>(param_id) else {
                    continue;
                };
                let Some(param_name) = self.ast.resolve(param.name) else {
                    continue;
                };

                if keyword_name == param_name && param.positional_only && !captures_keywords {
                    let span =
                        self.ast.get_node(keyword_id).map_or_else(Span::default, |node| node.span);

                    return Err(SemanticError::ArgumentError {
                        message: format!("Parameter '{keyword_name}' is positional-only"),
                        span,
                    });
                }
            }
        }

        Ok(())
    }

    fn check_positional_argument_modes(
        &self,
        call: &CallExpr,
        parameters: &[NodeID],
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
        }

        Ok(())
    }

    fn check_user_function_call_modes(&self, call: &CallExpr) -> Result<(), SemanticError> {
        let Ok(function_expr) = self.ast.get_as::<VariableExpr>(call.func) else {
            return Ok(());
        };
        let Some(function_name) = self.ast.resolve(function_expr.name) else {
            return Ok(());
        };
        let Some(symbol) = self.symbol_table.lookup_in_scope_chain(function_name) else {
            return Ok(());
        };
        let Ok(function_decl) = self.ast.get_as::<FunctionDecl>(symbol.definition_node) else {
            return Ok(());
        };

        self.check_positional_argument_modes(call, &function_decl.parameters)?;
        self.check_keyword_argument_modes(call, &function_decl.parameters)
    }

    /// Infers the type of an attribute access.
    fn infer_attribute_type(
        &mut self,
        attr_id: NodeID,
        attr: &AttributeExpr,
    ) -> Result<TypeID, SemanticError> {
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
    fn infer_binary_op_type(&mut self, binary_op: &BinaryOpExpr) -> Result<TypeID, SemanticError> {
        // Infer operand types
        let left_type_id = self.infer_expr_type(binary_op.left)?;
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
                Self::infer_arithmetic_type(&left_type, &right_type, binary_op.op)?
            }

            // Comparison and logical operators always return Bool
            BinaryOpKind::And
            | BinaryOpKind::Eq
            | BinaryOpKind::NotEq
            | BinaryOpKind::Lt
            | BinaryOpKind::LtEq
            | BinaryOpKind::Gt
            | BinaryOpKind::GtEq
            | BinaryOpKind::Is
            | BinaryOpKind::IsNot
            | BinaryOpKind::In
            | BinaryOpKind::NotIn
            | BinaryOpKind::Or => Type::Bool,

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
                        span: Span::default(),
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
    fn infer_call_type(&mut self, call: &CallExpr) -> Result<TypeID, SemanticError> {
        self.check_user_function_call_modes(call)?;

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

        // Infer argument types
        for &arg_id in &call.args {
            drop(self.infer_expr_type(arg_id));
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
            | Type::TypeVar(_)
            | Type::Union(_) => Type::Any,
        };

        Ok(self.type_env.add_type(return_type))
    }

    /// Infers the type of an expression, returning its type ID.
    pub(super) fn infer_expr_type(&mut self, expr_id: NodeID) -> Result<TypeID, SemanticError> {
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
                    self.infer_literal_type(literal)?
                } else if let Ok(var_expr) = self.ast.get_as::<VariableExpr>(expr_id) {
                    self.infer_variable_type(*var_expr)?
                } else if let Ok(binary_op) = self.ast.get_as::<BinaryOpExpr>(expr_id) {
                    self.infer_binary_op_type(binary_op)?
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
    ///
    /// # Errors
    ///
    /// Currently always returns `Ok`. The `Result` type is maintained for consistency
    /// with other type inference methods.
    #[allow(clippy::unnecessary_wraps)]
    fn infer_literal_type(&mut self, literal: &LiteralExpr) -> Result<TypeID, SemanticError> {
        let ty = match &literal.kind {
            LiteralValue::Bool(_) => Type::Bool,
            LiteralValue::Bytes(_) => Type::Bytes,
            LiteralValue::Ellipsis => Type::Any, // Ellipsis is special
            LiteralValue::Float(_) => Type::Float,
            LiteralValue::Int(_) => Type::Int,
            LiteralValue::None => Type::None,
            LiteralValue::String(_) => Type::Str,
        };

        Ok(self.type_env.add_type(ty))
    }

    /// Infers the type of a unary operation.
    fn infer_unary_op_type(&mut self, unary_op: &UnaryOpExpr) -> Result<TypeID, SemanticError> {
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
    ///
    /// # Errors
    ///
    /// Currently always returns `Ok`. The `Result` type is maintained for future
    /// error reporting of undefined variables.
    #[allow(clippy::unnecessary_wraps)]
    fn infer_variable_type(&mut self, var_expr: VariableExpr) -> Result<TypeID, SemanticError> {
        let name = self.ast.resolve(var_expr.name).unwrap_or("<unknown>");

        // Look up the variable's symbol in the symbol table
        if let Some(symbol) = self.symbol_table.lookup_in_scope_chain(name) {
            // Get the symbol's definition node
            let def_node_id = symbol.definition_node;

            // Look up the type for that declaration node
            if let Some(type_id) = self.type_env.get_node_type(def_node_id) {
                return Ok(type_id);
            }
        }

        // Default to Any if no type information found
        Ok(self.type_env.add_type(Type::Any))
    }

    /// Infers the result type of an arithmetic operation.
    ///
    /// # Errors
    ///
    /// Currently always returns `Ok`. The `Result` type is maintained for future
    /// error reporting of invalid type combinations.
    #[allow(clippy::unnecessary_wraps)]
    fn infer_arithmetic_type(
        left: &Type,
        right: &Type,
        op: BinaryOpKind,
    ) -> Result<Type, SemanticError> {
        match (left, right) {
            // Int + Int -> Int
            (Type::Int, Type::Int) => Ok(Type::Int),

            // Float + Float -> Float or Int + Float or Float + Int -> Float
            (Type::Float | Type::Int, Type::Float) | (Type::Float, Type::Int) => Ok(Type::Float),

            // String + String -> String (only for Add)
            (Type::Str, Type::Str) if matches!(op, BinaryOpKind::Add) => Ok(Type::Str),

            // List + List -> List (only for Add)
            (Type::List(left_elem), Type::List(right_elem)) if matches!(op, BinaryOpKind::Add) => {
                // Unify element types
                let unified = left_elem.unify(right_elem).unwrap_or(Type::Any);
                Ok(Type::List(Box::new(unified)))
            }

            // Any type propagates through operations (dynamic typing)
            // TODO: Properly validate and report errors for unsupported type combinations
            // For now, be permissive with other combinations
            (
                Type::Any
                | Type::Bool
                | Type::Bytes
                | Type::Class { .. }
                | Type::Dict(_, _)
                | Type::Float
                | Type::Function { .. }
                | Type::Int
                | Type::List(_)
                | Type::Never
                | Type::None
                | Type::Optional(_)
                | Type::Set(_)
                | Type::Str
                | Type::Tuple(_)
                | Type::TypeVar(_)
                | Type::Union(_),
                Type::Any
                | Type::Bool
                | Type::Bytes
                | Type::Class { .. }
                | Type::Dict(_, _)
                | Type::Float
                | Type::Function { .. }
                | Type::Int
                | Type::List(_)
                | Type::Never
                | Type::None
                | Type::Optional(_)
                | Type::Set(_)
                | Type::Str
                | Type::Tuple(_)
                | Type::TypeVar(_)
                | Type::Union(_),
            ) => Ok(Type::Any),
        }
    }

    /// Visits a node by its arena ID.
    pub(super) fn visit(&mut self, node_id: NodeID) -> Option<()> {
        self.visit_any(node_id)
    }
}

impl ASTVisitor for TypeChecker<'_> {
    type Output = ();

    fn ast(&self) -> &AST {
        self.ast
    }

    fn visit_any(&mut self, node_id: NodeID) -> Option<Self::Output> {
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
                    .visit_as::<AssignmentStmt>(node_id)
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
