//! Declaration symbol collection.

use typhon_ast::declarations::{
    AsyncFunctionDecl,
    ClassDecl,
    FunctionDecl,
    TypeDecl,
    VariableDecl,
};
use typhon_ast::node::NodeID;
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::SymbolCollector;
use crate::symbol::{ScopeKind, SymbolKind};

impl VisitNode<AsyncFunctionDecl> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, function: &AsyncFunctionDecl) -> VisitorResult<()> {
        // Similar to regular function
        let scope_id = self.enter_scope(ScopeKind::Function);

        self.symbol_table.associate_node_with_scope(node_id, scope_id);
        self.collect_parameters(&function.parameters);
        self.hoist_declarations(&function.body);

        for &stmt_id in &function.body {
            let _ = self.visit(stmt_id);
        }

        self.exit_scope();

        Ok(())
    }
}

impl VisitNode<ClassDecl> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, class: &ClassDecl) -> VisitorResult<()> {
        // Class name was already hoisted, enter class scope
        let scope_id = self.enter_scope(ScopeKind::Class);

        self.symbol_table.associate_node_with_scope(node_id, scope_id);

        // Hoist method declarations
        self.hoist_declarations(&class.body);

        // Process class body
        for &stmt_id in &class.body {
            let _ = self.visit(stmt_id);
        }

        self.exit_scope();

        Ok(())
    }
}

impl VisitNode<FunctionDecl> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, function: &FunctionDecl) -> VisitorResult<()> {
        // Function name was already hoisted, enter function scope
        let scope_id = self.enter_scope(ScopeKind::Function);

        self.symbol_table.associate_node_with_scope(node_id, scope_id);

        // Collect parameters
        self.collect_parameters(&function.parameters);

        // Hoist nested declarations in function body
        self.hoist_declarations(&function.body);

        // Process function body
        for &stmt_id in &function.body {
            let _ = self.visit(stmt_id);
        }

        self.exit_scope();

        Ok(())
    }
}

impl VisitNode<TypeDecl> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, type_decl: &TypeDecl) -> VisitorResult<()> {
        if let Some(name) = self.ast.resolve(type_decl.name) {
            self.define_symbol(name.to_string(), SymbolKind::Variable, node_id);
        }

        Ok(())
    }
}

impl VisitNode<VariableDecl> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, variable: &VariableDecl) -> VisitorResult<()> {
        if let Some(name) = self.ast.resolve(variable.name) {
            self.define_symbol(name.to_string(), SymbolKind::Variable, node_id);
        }

        // Visit the value expression if present
        if let Some(value_id) = variable.value {
            let _ = self.visit(value_id);
        }

        Ok(())
    }
}
