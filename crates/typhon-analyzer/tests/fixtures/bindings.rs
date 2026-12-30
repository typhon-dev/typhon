//! Collect symbols for a single statement while retaining the node under test.

use typhon_analyzer::symbol::SymbolTable;
use typhon_analyzer::visitors::SymbolCollector;
use typhon_ast::node::NodeId;

use crate::fixtures::AstFixtureBuilder;

pub(crate) enum BindingScenario {
    ContextManager,
    ExceptionHandler,
    LambdaAssignment,
}

pub(crate) struct CollectedBindingFixture {
    pub(crate) focus: NodeId,
    pub(crate) table: SymbolTable,
}

#[rstest::fixture]
pub(crate) fn collected_binding(
    #[default(BindingScenario::LambdaAssignment)] scenario: BindingScenario,
) -> CollectedBindingFixture {
    let mut builder = AstFixtureBuilder::new();
    let (statement, focus) = match scenario {
        BindingScenario::ContextManager => {
            let context = builder.variable("manager");
            let alias = builder.variable("resource");
            let body = vec![builder.pass_statement()];
            let statement = builder.with_statement(vec![(context, Some(alias))], body);

            (statement, alias)
        }
        BindingScenario::ExceptionHandler => {
            let exception_type = builder.variable("Exception");
            let alias = builder.variable("error");
            let try_body = vec![builder.assignment_int("attempted", 1)];
            let handler_body = vec![builder.assignment_int("handled", 1)];
            let statement = builder.try_except(exception_type, alias, try_body, handler_body);

            (statement, alias)
        }
        BindingScenario::LambdaAssignment => {
            let body = builder.variable("value");
            let lambda = builder.lambda(&["value"], body);
            let assignment = builder.assignment_node("mapper", lambda);

            (assignment, lambda)
        }
    };

    builder.push_statement(statement);

    let module = builder.finish();
    let table = SymbolCollector::new(&module.ast)
        .collect(module.module_id)
        .expect("symbol collection should succeed");

    CollectedBindingFixture { focus, table }
}
