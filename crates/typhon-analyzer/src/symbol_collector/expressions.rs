//! Expression symbol collection.

use typhon_ast::expressions::{
    DictComprehensionExpr,
    GeneratorExpr,
    LambdaExpr,
    ListComprehensionExpr,
    SetComprehensionExpr,
};
use typhon_ast::node::NodeID;
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::SymbolCollector;
use crate::symbol::ScopeKind;

impl VisitNode<DictComprehensionExpr> for SymbolCollector<'_> {
    fn visit_node(
        &mut self,
        node_id: NodeID,
        comprehension: &DictComprehensionExpr,
    ) -> VisitorResult<()> {
        let scope_id = self.enter_scope(ScopeKind::Comprehension);

        self.symbol_table.associate_node_with_scope(node_id, scope_id);

        for generator in &comprehension.generators {
            self.define_target_symbol(generator.target);

            let _ = self.visit(generator.iter);

            for &filter_id in &generator.ifs {
                let _ = self.visit(filter_id);
            }
        }

        let _ = self.visit(comprehension.key);
        let _ = self.visit(comprehension.value);

        self.exit_scope();

        Ok(())
    }
}

impl VisitNode<GeneratorExpr> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, comprehension: &GeneratorExpr) -> VisitorResult<()> {
        let scope_id = self.enter_scope(ScopeKind::Comprehension);

        self.symbol_table.associate_node_with_scope(node_id, scope_id);

        for generator in &comprehension.generators {
            self.define_target_symbol(generator.target);

            let _ = self.visit(generator.iter);

            for &filter_id in &generator.ifs {
                let _ = self.visit(filter_id);
            }
        }

        let _ = self.visit(comprehension.element);

        self.exit_scope();

        Ok(())
    }
}

impl VisitNode<LambdaExpr> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, lambda: &LambdaExpr) -> VisitorResult<()> {
        // Enter lambda scope
        let scope_id = self.enter_scope(ScopeKind::Lambda);

        self.symbol_table.associate_node_with_scope(node_id, scope_id);

        // Collect parameters
        self.collect_parameters(&lambda.parameters);

        // Visit body expression
        let _ = self.visit(lambda.body);

        self.exit_scope();

        Ok(())
    }
}

impl VisitNode<ListComprehensionExpr> for SymbolCollector<'_> {
    fn visit_node(
        &mut self,
        node_id: NodeID,
        comprehension: &ListComprehensionExpr,
    ) -> VisitorResult<()> {
        // Enter comprehension scope
        let scope_id = self.enter_scope(ScopeKind::Comprehension);

        self.symbol_table.associate_node_with_scope(node_id, scope_id);

        // Collect iteration variables from generators
        for generator in &comprehension.generators {
            // Define the target variable(s)
            self.define_target_symbol(generator.target);

            // Visit the iterable
            let _ = self.visit(generator.iter);

            // Visit filter conditions
            for &filter_id in &generator.ifs {
                let _ = self.visit(filter_id);
            }
        }

        // Visit the element expression
        let _ = self.visit(comprehension.element);

        self.exit_scope();

        Ok(())
    }
}

impl VisitNode<SetComprehensionExpr> for SymbolCollector<'_> {
    fn visit_node(
        &mut self,
        node_id: NodeID,
        comprehension: &SetComprehensionExpr,
    ) -> VisitorResult<()> {
        let scope_id = self.enter_scope(ScopeKind::Comprehension);

        self.symbol_table.associate_node_with_scope(node_id, scope_id);

        for generator in &comprehension.generators {
            self.define_target_symbol(generator.target);

            let _ = self.visit(generator.iter);

            for &filter_id in &generator.ifs {
                let _ = self.visit(filter_id);
            }
        }

        let _ = self.visit(comprehension.element);

        self.exit_scope();

        Ok(())
    }
}
