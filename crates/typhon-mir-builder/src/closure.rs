//! Closure lowering
//!
//! This module handles lowering of nested functions with captured variables to MIR.

use std::collections::HashSet;

use typhon_ast::declarations::{FunctionDecl, VariableDecl};
use typhon_ast::expressions::VariableExpr;
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AstNode, NodeId};
use typhon_ast::statements::{AnnotatedAssignmentStmt, AssignmentStmt};
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::function::MirCapture;
use typhon_mir::instr::{LocalId, MirConst, MirOp, Terminator, ValueId};
use typhon_mir::types::MirType;
use typhon_source::types::Span;

use crate::context::{CaptureInfo, LoweringContext};
use crate::error::{LoweringError, LoweringResult};

impl LoweringContext<'_, '_> {
    /// Analyzes what variables a function captures from its enclosing scope
    fn analyze_captures(&self, func_id: NodeId) -> LoweringResult<Vec<String>> {
        let node = self.ast().get_node(func_id).ok_or_else(|| LoweringError::InternalError {
            message: format!("Function node {func_id:?} not found"),
            span: Span::default(),
        })?;
        let func = node
            .data
            .get_as::<FunctionDecl>()
            .map_err(|e| LoweringError::InternalError { message: e, span: node.span })?;

        // Variables referenced in the function body
        let mut referenced = HashSet::new();

        // Variables defined in the function (params + local assignments)
        let mut defined = HashSet::new();

        // Add parameters to defined set
        for param_id in &func.parameters {
            if let Some(param_node) = self.ast().get_node(*param_id)
                && let Ok(param_ident) = param_node.data.get_as::<ParameterIdent>()
                && let Some(name) = self.ast().resolve(param_ident.name)
            {
                let _ = defined.insert(name.to_string());
            }
        }

        // Walk function body to find referenced and defined variables
        for stmt_id in &func.body {
            self.collect_variables(*stmt_id, &mut referenced, &mut defined)?;
        }

        // Captures are variables that are referenced but not defined locally
        // We don't filter by scope here because the outer function may not be fully lowered yet
        let mut captures: Vec<String> = referenced.difference(&defined).cloned().collect();

        // Sort for deterministic output
        captures.sort();

        Ok(captures)
    }

    /// Collects variables referenced and defined in a statement subtree
    fn collect_variables(
        &self,
        node_id: NodeId,
        referenced: &mut HashSet<String>,
        defined: &mut HashSet<String>,
    ) -> LoweringResult<()> {
        let node = self.ast().get_node(node_id).ok_or_else(|| LoweringError::InternalError {
            message: format!("Node {node_id:?} not found"),
            span: Span::default(),
        })?;

        // Check if this is a variable expression (reference)
        if let Ok(var) = node.data.get_as::<VariableExpr>() {
            if let Some(name) = self.ast().resolve(var.name) {
                let _ = referenced.insert(name.to_string());
            }

            return Ok(()); // Variable nodes don't have children to recurse on
        }

        if let Ok(declaration) = node.data.get_as::<VariableDecl>() {
            if let Some(name) = self.ast().resolve(declaration.name) {
                let _ = defined.insert(name.to_owned());
            }

            if let Some(value) = declaration.value {
                self.collect_variables(value, referenced, defined)?;
            }

            return Ok(());
        }

        if let Ok(assign) = node.data.get_as::<AnnotatedAssignmentStmt>() {
            let target = self.ast().ungrouped(assign.target);

            if let Ok(variable) = self.ast().get_as::<VariableExpr>(target)
                && let Some(name) = self.ast().resolve(variable.name)
            {
                let _ = defined.insert(name.to_string());
            } else {
                self.collect_variables(target, referenced, defined)?;
            }

            if let Some(value) = assign.value {
                self.collect_variables(value, referenced, defined)?;
            }

            return Ok(());
        }

        // Check if this is an assignment (definition)
        if let Ok(assign) = node.data.get_as::<AssignmentStmt>() {
            // Get the target - if it's a simple variable, mark it as defined
            if let Some(target_node) = self.ast().get_node(assign.target)
                && let Ok(var) = target_node.data.get_as::<VariableExpr>()
                && let Some(name) = self.ast().resolve(var.name)
            {
                let _ = defined.insert(name.to_string());
            }
            // Don't recurse on the assignment target, but do recurse on the value
            // (handled below by children() call)
        }

        // Recurse on all children using Visitable trait
        for child_id in node.data.children() {
            self.collect_variables(child_id, referenced, defined)?;
        }

        Ok(())
    }

    /// Lowers a nested function as a closure
    ///
    /// Analyzes captured variables and creates a closure with an environment.
    ///
    /// ## Errors
    ///
    /// Returns an error if the function node is not found or lowering fails.
    ///
    /// ## Panics
    ///
    /// Panics if the current function builder is not set when expected.
    pub fn lower_nested_function(&mut self, func_id: NodeId) -> LoweringResult<()> {
        let node = self.ast().get_node(func_id).ok_or_else(|| LoweringError::InternalError {
            message: format!("Function node {func_id:?} not found"),
            span: Span::default(),
        })?;
        let func = node
            .data
            .get_as::<FunctionDecl>()
            .map_err(|e| LoweringError::InternalError { message: e, span: node.span })?;

        // Analyze what variables this function captures
        let captures = self.analyze_captures(func_id)?;

        // Create function name (nested functions get mangled with parent name)
        let source_func_name =
            self.ast().resolve(func.name).ok_or_else(|| LoweringError::InternalError {
                message: format!("Function name not found: {func_id:?}"),
                span: node.span,
            })?;
        let parent_func = self.module().functions.last().map(|f| f.name.clone());
        let func_name = parent_func.map_or_else(
            || source_func_name.to_string(),
            |parent| format!("{parent}__{source_func_name}"),
        );

        // Build parameter list
        let mut params = vec![];

        for param_id in &func.parameters {
            if let Some(param_node) = self.ast().get_node(*param_id)
                && let Ok(param_ident) = param_node.data.get_as::<ParameterIdent>()
                && let Some(name) = self.ast().resolve(param_ident.name)
            {
                let param_ty = self.get_type(*param_id);

                params.push((name.to_string(), param_ty));
            }
        }

        // Get return type
        let return_type = func.return_type.map_or(MirType::None, |rt| self.get_type(rt));
        let return_type_clone = return_type.clone();

        // Create function builder
        let mut builder = FunctionBuilder::new(func_name.clone(), params.clone(), return_type);

        // Build MirCapture structs for the builder
        let mir_captures: Vec<MirCapture> = captures
            .iter()
            .enumerate()
            .map(|(idx, name)| {
                let ty = self.query_captured_type(name);
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "Preserve the existing wrapping 32-bit MIR local-index mapping."
                )]
                let source_local = LocalId(idx as u32);

                MirCapture { name: name.clone(), ty, source_local }
            })
            .collect();

        // Set captures on the builder
        builder.set_captures(mir_captures);

        // Create entry block
        let entry_block = builder.create_block();

        builder.switch_to_block(entry_block);

        // Save the old function builder
        let old_function = self.take_current_function();

        // Set new function as current
        self.set_current_function(Some(builder));

        // Create new closure scope with captures
        let capture_infos: Vec<CaptureInfo> = captures
            .iter()
            .enumerate()
            .map(|(index, name)| {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "Preserve the existing wrapping 32-bit MIR local-index mapping."
                )]
                let fallback_local = LocalId(index as u32);

                CaptureInfo {
                    name: name.clone(),
                    ty: self.query_captured_type(name),
                    source_local: self.get_local(name).unwrap_or(fallback_local),
                }
            })
            .collect();

        self.push_closure_scope(&capture_infos);

        // Register parameters as locals
        for (idx, param_id) in func.parameters.iter().enumerate() {
            if let Some(param_node) = self.ast().get_node(*param_id)
                && let Ok(param_ident) = param_node.data.get_as::<ParameterIdent>()
                && let Some(name) = self.ast().resolve(param_ident.name)
            {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "Preserve the existing wrapping 32-bit MIR local-index mapping."
                )]
                let local_id = LocalId(idx as u32);

                self.register_local(name.to_string(), local_id);
            }
        }

        // Lower function body
        self.lower_body(&func.body)?;

        // Ensure return
        if !self.is_current_block_terminated() {
            let builder = self.current_function()?;
            let none_val = builder.emit_value(MirOp::Const(MirConst::None));

            builder.set_terminator(Terminator::Return(Some(none_val)));
        }

        // Build the function
        let builder = self.take_current_function().unwrap();
        let mir_func = builder.build();

        // Pop closure scope
        self.pop_closure_scope();

        // Restore old function
        self.set_current_function(old_function);

        // Add function to module
        self.module_mut().functions.push(mir_func);

        // If we're in an enclosing function, emit CreateClosure instruction
        if self.current_function().is_ok() {
            // Collect local IDs and types first (immutable borrows)
            #[expect(
                clippy::needless_collect,
                reason = "Finish immutable context queries before mutably borrowing its function builder."
            )]
            let capture_locals: Vec<(LocalId, MirType)> = captures
                .iter()
                .filter_map(|name| {
                    let local_id = self.get_local(name).ok()?;
                    let ty = self.get_type_for_local(local_id);

                    Some((local_id, ty))
                })
                .collect();

            // Determine closure type
            let param_types: Vec<MirType> = params.iter().map(|(_, ty)| ty.clone()).collect();
            let captured_types: Vec<MirType> =
                captures.iter().map(|name| self.query_captured_type(name)).collect();
            let closure_ty = MirType::Closure {
                params: param_types,
                return_type: Box::new(return_type_clone),
                captured: captured_types,
            };

            // Now get mutable borrow and emit instructions
            let enclosing_builder = self.current_function()?;

            // Load all captures
            let capture_values: Vec<_> = capture_locals
                .into_iter()
                .map(|(local_id, ty)| {
                    enclosing_builder.emit_value(MirOp::Load { local: local_id, ty })
                })
                .collect();

            // Create the closure
            let closure_val = enclosing_builder.emit_value(MirOp::CreateClosure {
                function_name: func_name.clone(),
                captures: capture_values,
                ty: closure_ty,
            });

            // Store closure in a local variable so it can be referenced and called
            // The closure is stored with the function's name in the enclosing scope
            let closure_ty = MirType::Object { type_id: None };
            let closure_local = enclosing_builder.allocate_local(
                Some(func_name),
                closure_ty,
                false, // immutable
            );

            enclosing_builder
                .emit_effect(MirOp::Store { local: closure_local, value: closure_val });

            // Register the closure local so it can be referenced by name
            self.register_local(source_func_name.to_string(), closure_local);
        }

        Ok(())
    }

    /// Lowers a variable access, handling both locals and captures
    ///
    /// ## Errors
    ///
    /// Returns an error if the variable is not found in any scope.
    pub fn lower_variable_access(&mut self, name: &str) -> LoweringResult<ValueId> {
        // Check if it's a local variable
        if let Ok(local_id) = self.get_local(name) {
            let ty = self.get_type_for_local(local_id);
            let builder = self.current_function()?;

            return Ok(builder.emit_value(MirOp::Load { local: local_id, ty }));
        }

        // Check if it's a captured variable
        if let Some(capture_idx) = self.get_capture_index(name) {
            let capture_ty = self
                .get_capture_info(name)
                .map_or_else(|| MirType::Object { type_id: None }, |c| c.ty.clone());
            let builder = self.current_function()?;

            // For GetCapture, we need the closure value itself
            // We track the closure object through the current function context
            let closure_val = builder.allocate_value();

            return Ok(builder.emit_value(MirOp::GetCapture {
                closure: closure_val,
                index: capture_idx,
                ty: capture_ty,
            }));
        }

        // Otherwise it's a global or undefined variable
        Err(LoweringError::InternalError {
            message: format!("Undefined variable: {name}"),
            span: Span::default(),
        })
    }

    /// Lowers a variable assignment, handling both locals and captures
    ///
    /// ## Errors
    ///
    /// Returns an error if the assignment cannot be lowered.
    pub fn lower_variable_assignment(&mut self, name: &str, value: ValueId) -> LoweringResult<()> {
        // Check if it's a local variable
        if let Ok(local_id) = self.get_local(name) {
            let builder = self.current_function()?;

            builder.emit_effect(MirOp::Store { local: local_id, value });

            return Ok(());
        }

        // Check if it's a captured variable
        if let Some(capture_idx) = self.get_capture_index(name) {
            let builder = self.current_function()?;

            // For SetCapture, we need the closure value itself
            let closure_val = builder.allocate_value();

            builder.emit_effect(MirOp::SetCapture {
                closure: closure_val,
                index: capture_idx,
                value,
            });

            return Ok(());
        }

        // Otherwise it's a new local variable - allocate it
        let ty = Self::get_type_for_value(value);
        let name_str = name.to_string();
        let builder = self.current_function()?;
        let local_id = builder.allocate_local(Some(name_str.clone()), ty, true);

        builder.emit_effect(MirOp::Store { local: local_id, value });

        self.register_local(name_str, local_id);

        Ok(())
    }

    /// Queries the type of a captured value by name
    ///
    /// This helper method queries type information from the semantic analysis context
    /// for captured variables. Falls back to [`MirType::Object`] when unavailable.
    fn query_captured_type(&self, name: &str) -> MirType {
        self.query_name_type(name).unwrap_or(MirType::Object { type_id: None })
    }

    /// Gets the type for a value
    ///
    /// ## Type Tracking
    ///
    /// Currently returns [`MirType::Object`] with `type_id: None` as the default type for all
    /// values. This is a safe default for the MIR phase as Python's dynamic type system
    /// determines actual types at runtime.
    ///
    /// Type tracking now supported via `query_name_type()` from `LoweringContext`.
    /// Captured values can query their types from the semantic context when available.
    const fn get_type_for_value(_value: ValueId) -> MirType {
        // Use Object type as safe default - actual type determined at runtime
        MirType::Object { type_id: None }
    }
}
