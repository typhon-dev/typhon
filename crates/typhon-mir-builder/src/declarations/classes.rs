//! Class declaration lowering.

use typhon_ast::declarations::{ClassDecl, FunctionDecl};
use typhon_ast::expressions::{AttributeExpr, VariableExpr};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AnyNode, NodeId};
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::instr::{LocalId, MirConst, MirOp, Terminator};
use typhon_mir::module::{MethodInfo, MirField, MirTypeDef};
use typhon_mir::types::{MirType, TypeId};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

struct ClassBodyAnalysis {
    constructor: Option<String>,
    destructor: Option<String>,
    fields: Vec<MirField>,
    initializer: Option<String>,
    methods: Vec<MethodInfo>,
}

impl LoweringContext<'_, '_> {
    fn analyze_class_body(
        &mut self,
        body: &[NodeId],
        type_id: TypeId,
    ) -> LoweringResult<ClassBodyAnalysis> {
        let mut fields = vec![];
        let mut methods = vec![];
        let mut constructor = None;
        let mut initializer = None;
        let mut destructor = None;
        let mut slot_index = 0;

        for stmt_id in body {
            let node =
                self.ast().get_node(*stmt_id).ok_or_else(|| LoweringError::InternalError {
                    message: format!("Node {stmt_id:?} not found"),
                    span: Span::default(),
                })?;
            let Ok(func) = node.data.get_as::<FunctionDecl>() else {
                continue;
            };
            let method_info =
                self.create_method_info(func, &self.current_class().unwrap().0, slot_index)?;
            let method_name =
                self.ast().resolve(func.name).ok_or_else(|| LoweringError::InternalError {
                    message: format!("Method name not found: {stmt_id:?}"),
                    span: node.span,
                })?;

            if method_name == "__new__" {
                constructor = Some(method_info.function_name.clone());
            } else if method_name == "__init__" {
                initializer = Some(method_info.function_name.clone());
            } else if method_name == "__del__" {
                destructor = Some(method_info.function_name.clone());
            }

            methods.push(method_info);
            slot_index += 1;
        }

        for stmt_id in body {
            let node =
                self.ast().get_node(*stmt_id).ok_or_else(|| LoweringError::InternalError {
                    message: format!("Node {stmt_id:?} not found"),
                    span: Span::default(),
                })?;

            if let Ok(func) = node.data.get_as::<FunctionDecl>()
                && let Some(name) = self.ast().resolve(func.name)
                && name == "__init__"
            {
                fields = self.extract_fields_from_init(func)?;

                break;
            }
        }

        for stmt_id in body {
            let node =
                self.ast().get_node(*stmt_id).ok_or_else(|| LoweringError::InternalError {
                    message: format!("Node {stmt_id:?} not found"),
                    span: Span::default(),
                })?;

            if node.data.get_as::<FunctionDecl>().is_ok() {
                let class_name = self.current_class().unwrap().0.clone();

                self.lower_method(*stmt_id, &class_name, type_id)?;
            }
        }

        Ok(ClassBodyAnalysis { constructor, destructor, fields, initializer, methods })
    }

    fn create_method_info(
        &self,
        func: &FunctionDecl,
        class_name: &str,
        slot_index: usize,
    ) -> LoweringResult<MethodInfo> {
        let method_name =
            self.ast().resolve(func.name).ok_or_else(|| LoweringError::InternalError {
                message: format!("Method name not found in class {class_name}"),
                span: Span::default(),
            })?;
        let function_name = format!("{class_name}__{method_name}");
        let is_static = false;
        let is_class_method = false;
        let is_private = method_name.starts_with('_') && !method_name.starts_with("__");

        Ok(MethodInfo {
            name: method_name.to_string(),
            function_name,
            is_static,
            is_class_method,
            is_private,
            slot_index,
        })
    }

    fn extract_fields_from_init(&self, init_func: &FunctionDecl) -> LoweringResult<Vec<MirField>> {
        let mut fields: Vec<MirField> = vec![];

        for stmt_id in &init_func.body {
            if let Some(field) = self.try_extract_field_assignment(*stmt_id, fields.len())?
                && !fields.iter().any(|existing| existing.name == field.name)
            {
                fields.push(field);
            }
        }

        Ok(fields)
    }

    /// Lowers a class declaration to MIR.
    ///
    /// ## Errors
    ///
    /// Returns an error if the class node is not found or if lowering fails.
    pub fn lower_class(&mut self, class_id: NodeId) -> LoweringResult<TypeId> {
        self.lower_as::<ClassDecl>(class_id)
    }

    fn lower_method(
        &mut self,
        method_id: NodeId,
        class_name: &str,
        type_id: TypeId,
    ) -> LoweringResult<()> {
        let node = self.ast().get_node(method_id).ok_or_else(|| LoweringError::InternalError {
            message: format!("Method node {method_id:?} not found"),
            span: Span::default(),
        })?;
        let func = node
            .data
            .get_as::<FunctionDecl>()
            .map_err(|error| LoweringError::InternalError { message: error, span: node.span })?;
        let method_name =
            self.ast().resolve(func.name).ok_or_else(|| LoweringError::InternalError {
                message: format!("Method name not found: {method_id:?}"),
                span: node.span,
            })?;
        let mangled_name = format!("{class_name}__{method_name}");
        let mut params = vec![("self".to_string(), MirType::Object { type_id: Some(type_id) })];

        for param_id in &func.parameters {
            if let Some(param_node) = self.ast().get_node(*param_id)
                && let Ok(param_ident) = param_node.data.get_as::<ParameterIdent>()
                && let Some(name) = self.ast().resolve(param_ident.name)
                && name != "self"
            {
                let param_ty = self.get_type(*param_id);

                params.push((name.to_string(), param_ty));
            }
        }

        let return_type =
            func.return_type.map_or(MirType::None, |return_type| self.get_type(return_type));
        let mut builder = FunctionBuilder::new(mangled_name, params.clone(), return_type);
        let entry_block = builder.create_block();

        builder.switch_to_block(entry_block);

        self.set_current_function(Some(builder));
        self.register_local("self".to_string(), LocalId(0));

        for (idx, param_id) in func.parameters.iter().enumerate() {
            if let Some(param_node) = self.ast().get_node(*param_id)
                && let Ok(param_ident) = param_node.data.get_as::<ParameterIdent>()
                && let Some(name) = self.ast().resolve(param_ident.name)
                && name != "self"
            {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "Preserve the existing wrapping 32-bit MIR local-index mapping."
                )]
                let local_id = LocalId((idx + 1) as u32);

                self.register_local(name.to_string(), local_id);
            }
        }

        self.lower_body(&func.body)?;

        if !self.is_current_block_terminated() {
            let builder = self.current_function()?;
            let none_val = builder.emit_value(MirOp::Const(MirConst::None));

            builder.set_terminator(Terminator::Return(Some(none_val)));
        }

        let builder = self.take_current_function().unwrap();
        let mir_func = builder.build();

        self.module_mut().functions.push(mir_func);

        Ok(())
    }

    fn resolve_base_classes(&self, bases: &[NodeId]) -> Vec<TypeId> {
        let mut base_type_ids = vec![];

        for &base_id in bases {
            if let Some(node) = self.ast().get_node(base_id)
                && let Ok(var) = node.data.get_as::<VariableExpr>()
                && let Some(name) = self.ast().resolve(var.name)
                && let Some(type_id) = self.resolve_base_class(name)
            {
                base_type_ids.push(type_id);
            }
        }

        base_type_ids
    }

    fn try_extract_field_assignment(
        &self,
        stmt_id: NodeId,
        offset: usize,
    ) -> LoweringResult<Option<MirField>> {
        let node = self.ast().get_node(stmt_id).ok_or_else(|| LoweringError::InternalError {
            message: format!("Statement node {stmt_id:?} not found"),
            span: Span::default(),
        })?;
        let (target, field_type) = match &node.data {
            AnyNode::AssignmentStmt(assign) => (assign.target, assign.value),
            AnyNode::AnnotatedAssignmentStmt(assign) => {
                (self.ast().ungrouped(assign.target), assign.type_annotation)
            }
            _ => return Ok(None),
        };
        let target_node =
            self.ast().get_node(target).ok_or_else(|| LoweringError::InternalError {
                message: format!("Target node {target:?} not found"),
                span: Span::default(),
            })?;
        let Ok(attr) = target_node.data.get_as::<AttributeExpr>() else {
            return Ok(None);
        };
        let obj_node =
            self.ast().get_node(attr.value).ok_or_else(|| LoweringError::InternalError {
                message: format!("Object node {:?} not found", attr.value),
                span: Span::default(),
            })?;

        if let Ok(var) = obj_node.data.get_as::<VariableExpr>()
            && let Some(var_name) = self.ast().resolve(var.name)
            && var_name == "self"
            && let Some(attr_name) = self.ast().resolve(attr.name)
        {
            let field_ty = self.get_type(field_type);
            let field = MirField { name: attr_name.to_string(), ty: field_ty, offset };

            return Ok(Some(field));
        }

        Ok(None)
    }
}

impl Lower<ClassDecl> for LoweringContext<'_, '_> {
    type Output = TypeId;

    fn lower(&mut self, node_id: NodeId, class_decl: &ClassDecl) -> LoweringResult<TypeId> {
        let class_node =
            self.ast().get_node(node_id).ok_or_else(|| LoweringError::InternalError {
                message: format!("Class node {node_id:?} not found"),
                span: Span::default(),
            })?;
        let type_id = self.allocate_type_id();
        let base_type_ids = self.resolve_base_classes(&class_decl.bases);
        let class_name =
            self.ast().resolve(class_decl.name).ok_or_else(|| LoweringError::InternalError {
                message: format!("Class name not found: {node_id:?}"),
                span: class_node.span,
            })?;

        self.set_current_class(class_name.to_string(), type_id);

        let body = self.analyze_class_body(&class_decl.body, type_id)?;
        let type_def = MirTypeDef {
            name: class_name.to_string(),
            type_id,
            fields: body.fields,
            methods: body.methods,
            base_classes: base_type_ids,
            is_abstract: false,
            constructor: body.constructor,
            initializer: body.initializer,
            destructor: body.destructor,
        };

        self.module_mut().types.push(type_def);
        self.clear_current_class();

        Ok(type_id)
    }
}
