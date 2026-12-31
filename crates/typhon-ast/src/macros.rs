//! Declarative macros for reducing boilerplate in AST node implementations.
//!
//! This module contains macros that generate repetitive trait implementations
//! for the `AnyNode` enum and related types. These macros significantly reduce
//! code duplication and make it easier to add new node types.
//!
//! ## Design Philosophy
//!
//! Rather than manually writing hundreds of match arms for each trait implementation,
//! we use a master list of node variants and generate all implementations from it.
//! This approach provides several benefits:
//!
//! - **Single Source of Truth**: All node variants are defined in one place
//! - **Type Safety**: The compiler ensures all variants are handled
//! - **Maintainability**: Adding a new node type requires updating only the master list
//! - **Zero Runtime Cost**: All macros expand at compile time
//!
//! ## Usage
//!
//! The main macro is `for_each_node_variant!`, which invokes a callback macro
//! for each node variant in the AST. Other macros use this to generate their
//! implementations.

/// Master list of all AST node variants.
///
/// This macro defines the complete list of node variants in the AST, along with
/// their associated types and visitor method names. It serves as the single source
/// of truth for all trait implementations.
///
/// ## Format
///
/// Each line follows the pattern:
/// ```text
/// EnumVariant(Type) => visitor_method_name,
/// ```
///
/// ## Adding a New Node Type
///
/// To add a new node type to the AST:
///
/// 1. Add the node's struct definition to the appropriate module
/// 2. Add a new line to this macro following the pattern above
/// 3. Recompile - all trait implementations will be automatically updated
///
/// ## Example
///
/// ```rust
/// use typhon_ast::for_each_node_variant;
///
/// macro_rules! variant_names {
///     ($($variant:ident($payload:ty) => $visit:ident),* $(,)?) => {
///         [$(stringify!($variant)),*]
///     };
/// }
///
/// let names = for_each_node_variant!(variant_names);
/// assert!(names.contains(&"Module"));
/// ```
///
/// The callback macro will be invoked with all node variants as arguments.
#[macro_export]
macro_rules! for_each_node_variant {
    ($callback:ident) => {
        $callback! {
            AnnotatedAssignmentStmt(AnnotatedAssignmentStmt) => visit_annotated_assignment_stmt,
            ArgumentExpr(ArgumentExpr) => visit_argument_expr,
            AsPattern(AsPattern) => visit_as_pattern,
            AssertStmt(AssertStmt) => visit_assert_stmt,
            AssignmentExpr(AssignmentExpr) => visit_assignment_expr,
            AssignmentStmt(AssignmentStmt) => visit_assignment_stmt,
            AsyncForStmt(AsyncForStmt) => visit_async_for_stmt,
            AsyncFunctionDecl(AsyncFunctionDecl) => visit_async_function_decl,
            AsyncWithStmt(AsyncWithStmt) => visit_async_with_stmt,
            AttributeExpr(AttributeExpr) => visit_attribute_expr,
            AugmentedAssignmentStmt(AugmentedAssignmentStmt) => visit_augmented_assignment_stmt,
            AwaitExpr(AwaitExpr) => visit_await_expr,
            BinaryOpExpr(BinaryOpExpr) => visit_binary_op_expr,
            BreakStmt(BreakStmt) => visit_break_stmt,
            CallExpr(CallExpr) => visit_call_expr,
            CallableType(CallableType) => visit_callable_type,
            ClassDecl(ClassDecl) => visit_class_decl,
            ClassPattern(ClassPattern) => visit_class_pattern,
            BasicIdent(BasicIdent) => visit_basic_ident,
            ContinueStmt(ContinueStmt) => visit_continue_stmt,
            DeleteStmt(DeleteStmt) => visit_delete_stmt,
            DictExpr(DictExpr) => visit_dict_expr,
            DictComprehensionExpr(DictComprehensionExpr) => visit_dict_comprehension_expr,
            ExceptHandler(ExceptHandler) => visit_except_handler,
            ExpressionStmt(ExpressionStmt) => visit_expression_stmt,
            FmtStringExpr(FmtStringExpr) => visit_fmt_string_expr,
            ForStmt(ForStmt) => visit_for_stmt,
            FromImportStmt(FromImportStmt) => visit_from_import_stmt,
            FunctionDecl(FunctionDecl) => visit_function_decl,
            GeneratorExpr(GeneratorExpr) => visit_generator_expr,
            GenericType(GenericType) => visit_generic_type,
            GlobalStmt(GlobalStmt) => visit_global_stmt,
            GroupingExpr(GroupingExpr) => visit_grouping_expr,
            IdentifierPattern(IdentifierPattern) => visit_identifier_pattern,
            IfStmt(IfStmt) => visit_if_stmt,
            ImportStmt(ImportStmt) => visit_import_stmt,
            LambdaExpr(LambdaExpr) => visit_lambda_expr,
            ListExpr(ListExpr) => visit_list_expr,
            ListComprehensionExpr(ListComprehensionExpr) => visit_list_comprehension_expr,
            LiteralExpr(LiteralExpr) => visit_literal_expr,
            LiteralPattern(LiteralPattern) => visit_literal_pattern,
            LiteralType(LiteralType) => visit_literal_type,
            MappingPattern(MappingPattern) => visit_mapping_pattern,
            MatchStmt(MatchStmt) => visit_match_stmt,
            MatchCase(MatchCase) => visit_match_case,
            Module(Module) => visit_module,
            NonlocalStmt(NonlocalStmt) => visit_nonlocal_stmt,
            OrPattern(OrPattern) => visit_or_pattern,
            ParameterIdent(ParameterIdent) => visit_parameter_ident,
            PassStmt(PassStmt) => visit_pass_stmt,
            RaiseStmt(RaiseStmt) => visit_raise_stmt,
            ReturnStmt(ReturnStmt) => visit_return_stmt,
            SequencePattern(SequencePattern) => visit_sequence_pattern,
            SetExpr(SetExpr) => visit_set_expr,
            SetComprehensionExpr(SetComprehensionExpr) => visit_set_comprehension_expr,
            SliceExpr(SliceExpr) => visit_slice_expr,
            StarredExpr(StarredExpr) => visit_starred_expr,
            SubscriptionExpr(SubscriptionExpr) => visit_subscription_expr,
            TemplateStringExpr(TemplateStringExpr) => visit_template_string_expr,
            TernaryExpr(TernaryExpr) => visit_ternary_expr,
            TryStmt(TryStmt) => visit_try_stmt,
            TupleExpr(TupleExpr) => visit_tuple_expr,
            TupleType(TupleType) => visit_tuple_type,
            TypeDecl(TypeDecl) => visit_type_decl,
            UnaryOpExpr(UnaryOpExpr) => visit_unary_op_expr,
            UnionType(UnionType) => visit_union_type,
            VariableDecl(VariableDecl) => visit_variable_decl,
            VariableExpr(VariableExpr) => visit_variable_expr,
            WhileStmt(WhileStmt) => visit_while_stmt,
            WildcardPattern(WildcardPattern) => visit_wildcard_pattern,
            WithStmt(WithStmt) => visit_with_stmt,
            YieldExpr(YieldExpr) => visit_yield_expr,
            YieldFromExpr(YieldFromExpr) => visit_yield_from_expr,
        }
    };
}

/// Generates the `AstNode` trait implementation for `AnyNode`.
///
/// This macro creates the `AstNode` methods by generating match expressions that delegate to the
/// corresponding method on each variant's inner type.
///
/// ## Generated Methods
///
/// - `kind(&self) -> NodeKind`
/// - `children(&self) -> Vec<NodeId>`
///
/// ## Example
///
/// ```rust
/// use typhon_ast::ast::Ast;
/// use typhon_ast::modules::Module;
/// use typhon_ast::node::{AnyNode, AstNode, NodeKind};
///
/// let mut ast = Ast::new();
/// let name = ast.intern("main");
/// let node = AnyNode::Module(Module::new(name, vec![]));
/// assert_eq!(node.kind(), NodeKind::Module);
/// ```
#[macro_export]
macro_rules! impl_astnode_for_anynode {
    ($($variant:ident($type:ty) => $visit:ident),* $(,)?) => {
        impl $crate::node::AstNode for $crate::node::AnyNode {
            fn kind(&self) -> $crate::node::NodeKind {
                match self {
                    $(Self::$variant(node) => node.kind(),)*
                }
            }

            fn children(&self) -> Vec<$crate::node::NodeId> {
                match self {
                    $(Self::$variant(node) => node.children(),)*
                }
            }
        }
    };
}

/// Generates the `Display` trait implementation for `AnyNode`.
///
/// This macro creates the `fmt` method that delegates to the inner type's
/// `Display` implementation for each variant.
///
/// ## Generated Method
///
/// - `fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result`
///
/// ## Example
///
/// ```rust
/// use typhon_ast::ast::Ast;
/// use typhon_ast::modules::Module;
/// use typhon_ast::node::AnyNode;
///
/// let mut ast = Ast::new();
/// let name = ast.intern("main");
/// let node = AnyNode::Module(Module::new(name, vec![]));
/// assert_eq!(node.to_string(), format!("Module({name})"));
/// ```
#[macro_export]
macro_rules! impl_display_for_anynode {
    ($($variant:ident($type:ty) => $visit:ident),* $(,)?) => {
        impl std::fmt::Display for $crate::node::AnyNode {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(Self::$variant(node) => node.fmt(formatter),)*
                }
            }
        }
    };
}

/// Generates the complete `get_as<T>()` method implementation for `AnyNode`.
///
/// This macro creates a method that uses `Any` to check the concrete payload type
/// and return a strongly typed reference without pointer casts.
///
/// ## Example
///
/// ```rust
/// use typhon_ast::ast::Ast;
/// use typhon_ast::modules::Module;
/// use typhon_ast::node::AnyNode;
///
/// let mut ast = Ast::new();
/// let name = ast.intern("main");
/// let node = AnyNode::Module(Module::new(name, vec![]));
/// assert_eq!(node.get_as::<Module>().unwrap().name, name);
/// ```
#[macro_export]
macro_rules! impl_get_as_for_anynode {
    ($($variant:ident($type:ty) => $visit:ident),* $(,)?) => {
        impl $crate::node::AnyNode {
            /// Gets a strongly-typed reference to the inner node data.
            ///
            /// This method performs runtime type checking and returns a reference to the
            /// specific node type if the variant matches the requested type.
            ///
            /// ## Type Parameters
            ///
            /// - `T` - The specific node type to retrieve, such as `BinaryOpExpr`, `FunctionDecl`, etc.
            ///
            /// ## Returns
            ///
            /// A result containing a reference to the node of type `T`, or an error message
            /// if the type doesn't match.
            ///
            /// ## Example
            ///
            /// ```rust
            /// use typhon_ast::ast::Ast;
            /// use typhon_ast::modules::Module;
            /// use typhon_ast::node::AnyNode;
            ///
            /// let mut ast = Ast::new();
            /// let name = ast.intern("main");
            /// let node = AnyNode::Module(Module::new(name, vec![]));
            /// let module = node.get_as::<Module>().unwrap();
            /// assert_eq!(ast.resolve(module.name), Some("main"));
            /// ```
            ///
            /// ## Errors
            ///
            /// Returns an error if the node type doesn't match the requested type `T`.
            pub fn get_as<T: 'static>(&self) -> Result<&T, String> {
                let expected_type = std::any::type_name::<T>();
                let payload: &dyn std::any::Any = match self {
                    $(
                        Self::$variant(inner) => inner,
                    )*
                };

                payload.downcast_ref::<T>().ok_or_else(|| format!("Type mismatch: expected {}, got {:?}", expected_type, self.kind()))
            }
        }
    };
}
