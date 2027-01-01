//! Analyzer-owned semantic inputs with explicit scopes and declaration types.
//!
//! Flow fixtures run the validator; member fixtures run the type checker, which owns attribute
//! diagnostics. Neither fixture family executes a parser, collector, or name resolver.

use typhon_analyzer::analysis::WarningSeverity;
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::symbol::{ScopeKind, Symbol, SymbolKind};
use typhon_analyzer::types::Type;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::{FunctionDecl, VariableDecl};
use typhon_ast::expressions::{
    AttributeExpr,
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    ListExpr,
    LiteralExpr,
    LiteralValue,
    VariableExpr,
};
use typhon_ast::identifiers::{BasicIdent, ParameterIdent};
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::{
    AssignmentStmt,
    BreakStmt,
    ContinueStmt,
    ExpressionStmt,
    ForStmt,
    IfStmt,
    ReturnStmt,
    WhileStmt,
};
use typhon_source::types::Span;

use super::AnalyzerAstFixture;

/// Inputs for semantic validation and member type checking.
#[derive(Debug, Clone, Copy)]
pub(crate) enum SemanticScenario {
    AssignedBeforeUse,
    AssignmentAfterContinue,
    AssignmentInBothBranches,
    AssignmentInOneBranch,
    BreakInFunctionLoop,
    BreakOutsideFunctionLoop,
    ContinueInFunctionLoop,
    ContinueOutsideFunctionLoop,
    DictGet,
    DictKeys,
    EarlyReturn { with_fallback: bool },
    ElseReturn { exits_with_break: bool },
    ForElseControl { is_break: bool },
    InvalidAttribute,
    InvalidMethod,
    KnownMethodReference,
    ListAppend,
    ListExtend,
    MultipleAssignments,
    NestedLoops,
    NestedReturns,
    NoReturnAnnotation,
    ParameterIsInitialized,
    ReachableAfterConditional,
    ReadAfterContinue,
    Reassignment,
    ReturnsInBothBranches,
    SetAdd,
    SetRemove,
    SimpleIfStatement,
    StrSplit,
    StrUpper,
    UnreachableAfterBreak,
    UnreachableAfterContinue,
    UnreachableAfterContinueWithParameterIterable,
    UnreachableAfterReturn,
    UnusedVariable,
    UseBeforeAssignment,
    UsedVariable,
    WhileElseControl { is_break: bool },
}

/// Local vocabulary avoids changing the shared AST builder's private arena.
#[derive(Debug)]
struct SemanticBuilder {
    ast: Ast,
    bindings: Vec<(String, NodeId, SymbolKind)>,
    next_offset: usize,
}

impl SemanticBuilder {
    const fn new() -> Self {
        Self { ast: Ast::new(), bindings: vec![], next_offset: 10 }
    }

    fn alloc(&mut self, kind: NodeKind, node: AnyNode) -> NodeId {
        let span = Span::new(self.next_offset, self.next_offset + 1);

        self.next_offset += 10;

        self.ast.alloc_node(kind, node, span)
    }

    fn assign(&mut self, name: &str, value: NodeId) -> NodeId {
        let target = self.variable(name);
        let statement = self.alloc(
            NodeKind::Statement,
            AnyNode::AssignmentStmt(AssignmentStmt::new(target, value)),
        );

        self.bindings.push((name.to_string(), target, SymbolKind::Variable));

        statement
    }

    fn assign_int(&mut self, name: &str, value: i64) -> NodeId {
        let value = self.int(value);

        self.assign(name, value)
    }

    fn branch(&mut self, body: Vec<NodeId>, else_body: Option<Vec<NodeId>>) -> NodeId {
        let condition = self.condition();

        self.alloc(
            NodeKind::Statement,
            AnyNode::IfStmt(IfStmt::new(condition, body, vec![], else_body)),
        )
    }

    fn break_statement(&mut self) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::BreakStmt(BreakStmt::new()))
    }

    fn condition(&mut self) -> NodeId {
        let raw = self.ast.intern("True");

        self.alloc(
            NodeKind::Expression,
            AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Bool(true), raw)),
        )
    }

    fn continue_statement(&mut self) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::ContinueStmt(ContinueStmt::new()))
    }

    fn declaration(&mut self, name: &str, value: NodeId) -> NodeId {
        let interned = self.ast.intern(name);
        let declaration = self.alloc(
            NodeKind::Declaration,
            AnyNode::VariableDecl(VariableDecl::new(interned).with_value(value)),
        );

        self.bindings.push((name.to_string(), declaration, SymbolKind::Variable));

        declaration
    }

    fn expression_statement(&mut self, value: NodeId) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::ExpressionStmt(ExpressionStmt::new(value)))
    }

    fn finish(
        mut self,
        parameters: &[&str],
        typed_return: bool,
        body: Vec<NodeId>,
        focus: NodeId,
    ) -> SemanticFixture {
        let mut context = AnalysisContext::new();
        let module_scope = context.symbol_table.module_scope().expect("module scope exists");
        let function_scope =
            context.symbol_table.create_scope(ScopeKind::Function, Some(module_scope));
        let parameters = parameters
            .iter()
            .map(|name| {
                let interned = self.ast.intern(name);
                let parameter = self.alloc(
                    NodeKind::Identifier,
                    AnyNode::ParameterIdent(ParameterIdent::new(interned)),
                );

                self.bindings.push(((*name).to_string(), parameter, SymbolKind::Parameter));

                parameter
            })
            .collect();
        let function_name = self.ast.intern("scenario");
        let mut function = FunctionDecl::new(function_name, parameters, body);

        if typed_return {
            let name = self.ast.intern("int");
            let annotation =
                self.alloc(NodeKind::Identifier, AnyNode::BasicIdent(BasicIdent::new(name)));

            function = function.with_return_type(annotation);

            let type_id = context.type_env.add_type(Type::Int);

            context.type_env.set_node_type(annotation, type_id);
        }

        let function_id = self.alloc(NodeKind::Declaration, AnyNode::FunctionDecl(function));

        context.symbol_table.associate_node_with_scope(function_id, function_scope);
        context
            .symbol_table
            .define_symbol(
                "scenario".to_string(),
                Symbol::new(
                    "scenario".to_string(),
                    SymbolKind::Function,
                    function_id,
                    self.ast.get_node(function_id).expect("function exists").span,
                    module_scope,
                ),
            )
            .expect("unique function symbol");
        context.symbol_table.enter_scope(function_scope);

        for (name, definition, kind) in self.bindings {
            // Reassignment changes a value, not the identity of its local binding.
            if context.symbol_table.lookup_in_scope_chain(&name).is_some() {
                continue;
            }

            let symbol = Symbol::new(
                name.clone(),
                kind,
                definition,
                self.ast.get_node(definition).expect("binding exists").span,
                function_scope,
            );

            context.symbol_table.define_symbol(name, symbol).expect("unique local binding");
        }

        let _ = context.symbol_table.exit_scope();
        let name = self.ast.intern("semantics");
        let module_id = self.ast.alloc_node(
            NodeKind::Module,
            AnyNode::Module(Module::new(name, vec![function_id])),
            Span::new(0, 1),
        );

        self.ast.set_root(module_id);

        SemanticFixture { context, focus, input: AnalyzerAstFixture { ast: self.ast, module_id } }
    }

    fn for_loop(&mut self, target: &str, iterable: &str, body: Vec<NodeId>) -> NodeId {
        let target_node = self.variable(target);
        let iterable = self.variable(iterable);

        self.bindings.push((target.to_string(), target_node, SymbolKind::Variable));

        self.alloc(NodeKind::Statement, AnyNode::ForStmt(ForStmt::new(target_node, iterable, body)))
    }

    fn int(&mut self, value: i64) -> NodeId {
        let raw = self.ast.intern(value.to_string());

        self.alloc(
            NodeKind::Expression,
            AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(value), raw)),
        )
    }

    fn return_int(&mut self, value: i64) -> NodeId {
        let value = self.int(value);

        self.return_node(value)
    }

    fn return_node(&mut self, value: NodeId) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::ReturnStmt(ReturnStmt::new(Some(value))))
    }

    fn variable(&mut self, name: &str) -> NodeId {
        let name = self.ast.intern(name);

        self.alloc(NodeKind::Expression, AnyNode::VariableExpr(VariableExpr::new(name)))
    }

    fn while_loop(&mut self, body: Vec<NodeId>) -> NodeId {
        let condition = self.condition();

        self.alloc(NodeKind::Statement, AnyNode::WhileStmt(WhileStmt::new(condition, body)))
    }
}

/// A stage input and the node whose diagnostic, warning, or inferred type is observed.
#[derive(Debug)]
pub(crate) struct SemanticFixture {
    pub(crate) context: AnalysisContext,
    pub(crate) focus: NodeId,
    pub(crate) input: AnalyzerAstFixture,
}

impl SemanticFixture {
    fn assigned_before_use() -> Self {
        let mut builder = SemanticBuilder::new();
        let assignment = builder.assign_int("value", 5);
        let value = builder.variable("value");
        let result = builder.return_node(value);

        builder.finish(&[], false, vec![assignment, result], value)
    }

    fn assignment_in_both_branches() -> Self {
        let mut builder = SemanticBuilder::new();
        let then_assignment = builder.assign_int("value", 1);
        let else_assignment = builder.assign_int("value", 2);
        let branch = builder.branch(vec![then_assignment], Some(vec![else_assignment]));
        let value = builder.variable("value");
        let result = builder.return_node(value);

        builder.finish(&[], false, vec![branch, result], value)
    }

    fn assignment_in_one_branch() -> Self {
        let mut builder = SemanticBuilder::new();
        let assignment = builder.assign_int("value", 1);
        let branch = builder.branch(vec![assignment], None);
        let value = builder.variable("value");
        let result = builder.return_node(value);

        builder.finish(&[], false, vec![branch, result], value)
    }

    fn break_in_function_loop() -> Self {
        let mut builder = SemanticBuilder::new();
        let stop = builder.break_statement();
        let branch = builder.branch(vec![stop], None);
        let loop_node = builder.while_loop(vec![branch]);

        builder.finish(&[], false, vec![loop_node], stop)
    }

    fn break_outside_function_loop() -> Self {
        let mut builder = SemanticBuilder::new();
        let stop = builder.break_statement();

        builder.finish(&[], false, vec![stop], stop)
    }

    fn continue_in_function_loop() -> Self {
        let mut builder = SemanticBuilder::new();
        let skip = builder.continue_statement();
        let branch = builder.branch(vec![skip], None);
        let item = builder.variable("item");
        let usage = builder.expression_statement(item);
        let loop_node = builder.for_loop("item", "items", vec![branch, usage]);

        builder.finish(&["items"], false, vec![loop_node], skip)
    }

    fn continue_outside_function_loop() -> Self {
        let mut builder = SemanticBuilder::new();
        let skip = builder.continue_statement();

        builder.finish(&[], false, vec![skip], skip)
    }

    fn dict_get() -> Self {
        Self::member_access(
            Type::Dict(Box::new(Type::Str), Box::new(Type::Int)),
            "get",
            Some(vec![Type::Str, Type::Int]),
        )
    }

    fn dict_keys() -> Self {
        Self::member_access(
            Type::Dict(Box::new(Type::Str), Box::new(Type::Int)),
            "keys",
            Some(vec![]),
        )
    }

    fn invalid_attribute() -> Self {
        Self::member_access(Type::List(Box::new(Type::Int)), "nonexistent_attr", None)
    }

    fn invalid_method() -> Self {
        Self::member_access(Type::List(Box::new(Type::Int)), "nonexistent_method", Some(vec![]))
    }

    fn known_method_reference() -> Self {
        Self::member_access(Type::Str, "upper", None)
    }

    fn list_append() -> Self {
        Self::member_access(Type::List(Box::new(Type::Int)), "append", Some(vec![Type::Int]))
    }

    fn list_extend() -> Self {
        Self::member_access(
            Type::List(Box::new(Type::Int)),
            "extend",
            Some(vec![Type::List(Box::new(Type::Int))]),
        )
    }

    /// Only parameter declaration types are preseeded, never member or call results.
    fn member_access(receiver_type: Type, member: &str, arguments: Option<Vec<Type>>) -> Self {
        let mut builder = SemanticBuilder::new();
        let receiver = builder.variable("receiver");
        let name = builder.ast.intern(member);
        let attribute = builder.alloc(
            NodeKind::Expression,
            AnyNode::AttributeExpr(AttributeExpr::new(receiver, name)),
        );
        let mut parameters = vec!["receiver".to_string()];
        let mut argument_types = vec![];
        let expression = arguments.map_or(attribute, |arguments| {
            let args = arguments
                .into_iter()
                .enumerate()
                .map(|(index, ty)| {
                    let name = format!("argument_{index}");
                    let argument = builder.variable(&name);

                    parameters.push(name.clone());
                    argument_types.push((name, ty));

                    argument
                })
                .collect();

            builder.alloc(
                NodeKind::Expression,
                AnyNode::CallExpr(CallExpr::new(attribute, args, vec![])),
            )
        });
        let result = builder.return_node(expression);
        let parameter_names: Vec<_> = parameters.iter().map(String::as_str).collect();
        let mut fixture = builder.finish(&parameter_names, false, vec![result], expression);

        argument_types.push(("receiver".to_string(), receiver_type));

        for (name, ty) in argument_types {
            let definition = fixture
                .context
                .symbol_table
                .lookup_symbol(&name)
                .expect("parameter binding seeded")
                .definition_node;
            let type_id = fixture.context.type_env.add_type(ty);

            fixture.context.type_env.set_node_type(definition, type_id);
        }

        fixture
    }

    fn multiple_assignments() -> Self {
        let mut builder = SemanticBuilder::new();
        let first = builder.assign_int("left", 1);
        let second = builder.assign_int("right", 2);
        let left = builder.variable("left");
        let right = builder.variable("right");
        let sum = builder.alloc(
            NodeKind::Expression,
            AnyNode::BinaryOpExpr(BinaryOpExpr::new(BinaryOpKind::Add, left, right)),
        );
        let third = builder.assign("total", sum);
        let value = builder.variable("total");
        let result = builder.return_node(value);

        builder.finish(&[], false, vec![first, second, third, result], value)
    }

    fn nested_loops() -> Self {
        let mut builder = SemanticBuilder::new();
        let stop = builder.break_statement();
        let branch = builder.branch(vec![stop], None);
        let inner = builder.for_loop("inner_item", "items", vec![branch]);
        let outer = builder.for_loop("outer_item", "items", vec![inner]);

        builder.finish(&["items"], false, vec![outer], stop)
    }

    fn nested_returns() -> Self {
        let mut builder = SemanticBuilder::new();
        let first = builder.return_int(1);
        let inner = builder.branch(vec![first], None);
        let second = builder.return_int(2);
        let outer = builder.branch(vec![inner, second], None);
        let fallback = builder.return_int(0);

        builder.finish(&[], true, vec![outer, fallback], fallback)
    }

    fn no_return_annotation() -> Self {
        let mut builder = SemanticBuilder::new();
        let assignment = builder.assign_int("value", 5);

        builder.finish(&[], false, vec![assignment], assignment)
    }

    fn parameter_is_initialized() -> Self {
        let mut builder = SemanticBuilder::new();
        let value = builder.variable("parameter");
        let result = builder.return_node(value);

        builder.finish(&["parameter"], false, vec![result], value)
    }

    fn reachable_after_conditional() -> Self {
        let mut builder = SemanticBuilder::new();
        let early = builder.return_int(1);
        let branch = builder.branch(vec![early], None);
        let fallback = builder.return_int(2);

        builder.finish(&[], true, vec![branch, fallback], fallback)
    }

    fn reassignment() -> Self {
        let mut builder = SemanticBuilder::new();
        let first = builder.assign_int("value", 1);
        let second = builder.assign_int("value", 2);
        let third = builder.assign_int("value", 3);
        let value = builder.variable("value");
        let result = builder.return_node(value);

        builder.finish(&[], false, vec![first, second, third, result], value)
    }

    fn returns_in_both_branches() -> Self {
        let mut builder = SemanticBuilder::new();
        let first = builder.return_int(1);
        let second = builder.return_int(2);
        let branch = builder.branch(vec![first], Some(vec![second]));

        builder.finish(&[], true, vec![branch], branch)
    }

    fn set_add() -> Self {
        Self::member_access(Type::Set(Box::new(Type::Int)), "add", Some(vec![Type::Int]))
    }

    fn set_remove() -> Self {
        Self::member_access(Type::Set(Box::new(Type::Int)), "remove", Some(vec![Type::Int]))
    }

    fn simple_if_statement() -> Self {
        let mut builder = SemanticBuilder::new();
        let assignment = builder.assign_int("value", 5);
        let value = builder.variable("value");
        let zero = builder.int(0);
        let condition = builder.alloc(
            NodeKind::Expression,
            AnyNode::BinaryOpExpr(BinaryOpExpr::new(BinaryOpKind::Gt, value, zero)),
        );
        let early = builder.return_int(1);
        let branch = builder.alloc(
            NodeKind::Statement,
            AnyNode::IfStmt(IfStmt::new(condition, vec![early], vec![], None)),
        );
        let fallback = builder.return_int(0);

        builder.finish(&[], true, vec![assignment, branch, fallback], fallback)
    }

    fn str_split() -> Self {
        Self::member_access(Type::Str, "split", Some(vec![Type::Str]))
    }

    fn str_upper() -> Self {
        Self::member_access(Type::Str, "upper", Some(vec![]))
    }

    fn unreachable_after_break() -> Self {
        let mut builder = SemanticBuilder::new();
        let stop = builder.break_statement();
        let unreachable = builder.assign_int("value", 5);
        let loop_node = builder.while_loop(vec![stop, unreachable]);

        builder.finish(&[], false, vec![loop_node], unreachable)
    }

    fn unreachable_after_continue() -> Self {
        let mut builder = SemanticBuilder::new();
        let initial = builder.assign_int("value", 0);
        let skip = builder.continue_statement();
        let unreachable = builder.assign_int("value", 5);
        let elements = vec![builder.int(1), builder.int(2), builder.int(3)];
        let iterable =
            builder.alloc(NodeKind::Expression, AnyNode::ListExpr(ListExpr::new(elements)));
        let target = builder.variable("item");

        builder.bindings.push(("item".to_string(), target, SymbolKind::Variable));

        let loop_node = builder.alloc(
            NodeKind::Statement,
            AnyNode::ForStmt(ForStmt::new(target, iterable, vec![skip, unreachable])),
        );

        builder.finish(&[], false, vec![initial, loop_node], unreachable)
    }

    fn unreachable_after_continue_with_parameter_iterable() -> Self {
        let mut builder = SemanticBuilder::new();
        let initial = builder.assign_int("value", 0);
        let skip = builder.continue_statement();
        let unreachable = builder.assign_int("value", 5);
        let loop_node = builder.for_loop("item", "items", vec![skip, unreachable]);

        builder.finish(&["items"], false, vec![initial, loop_node], unreachable)
    }

    fn unreachable_after_return() -> Self {
        let mut builder = SemanticBuilder::new();
        let result = builder.return_int(1);
        let unreachable = builder.assign_int("value", 5);

        builder.finish(&[], true, vec![result, unreachable], unreachable)
    }

    fn unused_variable() -> Self {
        let mut builder = SemanticBuilder::new();
        let literal = builder.int(5);
        let declaration = builder.declaration("unused", literal);
        let result = builder.return_int(10);

        builder.finish(&[], true, vec![declaration, result], declaration)
    }

    fn use_before_assignment() -> Self {
        let mut builder = SemanticBuilder::new();
        let value = builder.variable("value");
        let usage = builder.expression_statement(value);
        let assignment = builder.assign_int("value", 5);

        builder.finish(&[], false, vec![usage, assignment], value)
    }

    fn used_variable() -> Self {
        let mut builder = SemanticBuilder::new();
        let literal = builder.int(5);
        let declaration = builder.declaration("used", literal);
        let value = builder.variable("used");
        let result = builder.return_node(value);

        builder.finish(&[], false, vec![declaration, result], declaration)
    }

    pub(crate) fn assert_unreachable_warning(mut self) {
        let expected_span = self.focus_span();
        let result = self.context.validate_semantics(&self.input.ast, self.input.module_id);

        assert!(result.is_ok(), "dead code must warn, not fail validation: {result:?}");

        let warnings = self.context.warnings();

        assert_eq!(warnings.len(), 1, "unexpected warnings: {warnings:?}");
        assert!(warnings[0].message.starts_with("Unreachable code in block "));
        assert_eq!(warnings[0].severity, WarningSeverity::Warning);
        assert_eq!(warnings[0].span, expected_span);
    }

    pub(crate) fn focus_span(&self) -> Span {
        self.input.ast.get_node(self.focus).expect("fixture focus exists").span
    }
}

#[rstest::fixture]
pub(crate) fn semantic(
    #[default(SemanticScenario::EarlyReturn { with_fallback: true })] scenario: SemanticScenario,
) -> SemanticFixture {
    match scenario {
        SemanticScenario::AssignedBeforeUse => SemanticFixture::assigned_before_use(),
        SemanticScenario::AssignmentInBothBranches => {
            SemanticFixture::assignment_in_both_branches()
        }
        SemanticScenario::AssignmentInOneBranch => SemanticFixture::assignment_in_one_branch(),
        SemanticScenario::BreakInFunctionLoop => SemanticFixture::break_in_function_loop(),
        SemanticScenario::BreakOutsideFunctionLoop => {
            SemanticFixture::break_outside_function_loop()
        }
        SemanticScenario::ContinueInFunctionLoop => SemanticFixture::continue_in_function_loop(),
        SemanticScenario::ContinueOutsideFunctionLoop => {
            SemanticFixture::continue_outside_function_loop()
        }
        SemanticScenario::DictGet => SemanticFixture::dict_get(),
        SemanticScenario::DictKeys => SemanticFixture::dict_keys(),
        SemanticScenario::InvalidAttribute => SemanticFixture::invalid_attribute(),
        SemanticScenario::InvalidMethod => SemanticFixture::invalid_method(),
        SemanticScenario::KnownMethodReference => SemanticFixture::known_method_reference(),
        SemanticScenario::ListAppend => SemanticFixture::list_append(),
        SemanticScenario::ListExtend => SemanticFixture::list_extend(),
        SemanticScenario::MultipleAssignments => SemanticFixture::multiple_assignments(),
        SemanticScenario::NestedLoops => SemanticFixture::nested_loops(),
        SemanticScenario::NestedReturns => SemanticFixture::nested_returns(),
        SemanticScenario::NoReturnAnnotation => SemanticFixture::no_return_annotation(),
        SemanticScenario::ParameterIsInitialized => SemanticFixture::parameter_is_initialized(),
        SemanticScenario::ReachableAfterConditional => {
            SemanticFixture::reachable_after_conditional()
        }
        SemanticScenario::Reassignment => SemanticFixture::reassignment(),
        SemanticScenario::ReturnsInBothBranches => SemanticFixture::returns_in_both_branches(),
        SemanticScenario::SetAdd => SemanticFixture::set_add(),
        SemanticScenario::SetRemove => SemanticFixture::set_remove(),
        SemanticScenario::SimpleIfStatement => SemanticFixture::simple_if_statement(),
        SemanticScenario::StrSplit => SemanticFixture::str_split(),
        SemanticScenario::StrUpper => SemanticFixture::str_upper(),
        SemanticScenario::UnreachableAfterBreak => SemanticFixture::unreachable_after_break(),
        SemanticScenario::UnreachableAfterContinue => SemanticFixture::unreachable_after_continue(),
        SemanticScenario::UnreachableAfterContinueWithParameterIterable => {
            SemanticFixture::unreachable_after_continue_with_parameter_iterable()
        }
        SemanticScenario::UnreachableAfterReturn => SemanticFixture::unreachable_after_return(),
        SemanticScenario::UnusedVariable => SemanticFixture::unused_variable(),
        SemanticScenario::UseBeforeAssignment => SemanticFixture::use_before_assignment(),
        SemanticScenario::UsedVariable => SemanticFixture::used_variable(),
        SemanticScenario::ForElseControl { is_break }
        | SemanticScenario::WhileElseControl { is_break } => {
            let mut builder = SemanticBuilder::new();
            let transfer =
                if is_break { builder.break_statement() } else { builder.continue_statement() };
            let stop = builder.break_statement();

            if matches!(scenario, SemanticScenario::ForElseControl { .. }) {
                let target = builder.variable("item");
                let iterable = builder.variable("items");
                let statement =
                    ForStmt::new(target, iterable, vec![stop]).with_else_body(vec![transfer]);
                let loop_node = builder.alloc(NodeKind::Statement, AnyNode::ForStmt(statement));

                return builder.finish(&["items"], false, vec![loop_node], transfer);
            }

            let condition = builder.condition();
            let statement = WhileStmt::new(condition, vec![stop]).with_else_body(vec![transfer]);
            let loop_node = builder.alloc(NodeKind::Statement, AnyNode::WhileStmt(statement));

            builder.finish(&[], false, vec![loop_node], transfer)
        }
        SemanticScenario::AssignmentAfterContinue => {
            let mut builder = SemanticBuilder::new();
            let skip = builder.continue_statement();
            let unreachable = builder.assign_int("value", 5);
            let loop_node = builder.for_loop("item", "items", vec![skip, unreachable]);
            let value = builder.variable("value");
            let result = builder.return_node(value);

            builder.finish(&["items"], true, vec![loop_node, result], value)
        }
        SemanticScenario::EarlyReturn { with_fallback } => {
            let mut builder = SemanticBuilder::new();
            let value = builder.variable("item");
            let result = builder.return_node(value);
            let branch = builder.branch(vec![result], None);
            let range = builder.variable("range");
            let limit = builder.int(10);
            let iterable = builder.alloc(
                NodeKind::Expression,
                AnyNode::CallExpr(CallExpr::new(range, vec![limit], vec![])),
            );
            let target = builder.variable("item");

            builder.bindings.push(("item".to_string(), target, SymbolKind::Variable));

            let loop_node = builder.alloc(
                NodeKind::Statement,
                AnyNode::ForStmt(ForStmt::new(target, iterable, vec![branch])),
            );

            if !with_fallback {
                return builder.finish(&[], true, vec![loop_node], result);
            }

            let fallback = builder.return_int(-1);

            builder.finish(&[], true, vec![loop_node, fallback], fallback)
        }
        SemanticScenario::ElseReturn { exits_with_break } => {
            let mut builder = SemanticBuilder::new();
            let transfer = if exits_with_break {
                builder.break_statement()
            } else {
                builder.continue_statement()
            };
            let result = builder.return_int(1);
            let target = builder.variable("item");
            let iterable = builder.variable("items");
            let statement =
                ForStmt::new(target, iterable, vec![transfer]).with_else_body(vec![result]);
            let loop_node = builder.alloc(NodeKind::Statement, AnyNode::ForStmt(statement));

            builder.finish(&["items"], true, vec![loop_node], result)
        }
        SemanticScenario::ReadAfterContinue => {
            let mut builder = SemanticBuilder::new();
            let skip = builder.continue_statement();
            let item = builder.variable("item");
            let unreachable = builder.expression_statement(item);
            let loop_node = builder.for_loop("item", "items", vec![skip, unreachable]);

            builder.finish(&["items"], false, vec![loop_node], unreachable)
        }
    }
}
