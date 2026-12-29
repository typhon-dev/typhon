//! Collect symbols for a single statement while retaining the node under test.

use typhon_analyzer::symbol::SymbolTable;
use typhon_analyzer::visitors::SymbolCollector;
use typhon_ast::node::NodeID;

use crate::fixtures::ASTFixtureBuilder;

pub(crate) fn context_manager(builder: &mut ASTFixtureBuilder) -> (NodeID, NodeID) {
    let context = builder.variable("manager");
    let alias = builder.variable("resource");
    let body = vec![builder.pass_statement()];
    let statement = builder.with_statement(vec![(context, Some(alias))], body);

    (statement, alias)
}

pub(crate) fn exception_handler(builder: &mut ASTFixtureBuilder) -> (NodeID, NodeID) {
    let exception_type = builder.variable("Exception");
    let alias = builder.variable("error");
    let try_body = vec![builder.assignment_int("attempted", 1)];
    let handler_body = vec![builder.assignment_int("handled", 1)];
    let statement = builder.try_except(exception_type, alias, try_body, handler_body);

    (statement, alias)
}

pub(crate) fn lambda_assignment(builder: &mut ASTFixtureBuilder) -> (NodeID, NodeID) {
    let body = builder.variable("value");
    let lambda = builder.lambda(&["value"], body);
    let assignment = builder.assignment_node("mapper", lambda);

    (assignment, lambda)
}

#[rstest::fixture]
pub(crate) fn collected_binding(
    #[default(lambda_assignment)] build: fn(&mut ASTFixtureBuilder) -> (NodeID, NodeID),
) -> (SymbolTable, NodeID) {
    let mut builder = ASTFixtureBuilder::new();
    let (statement, focus) = build(&mut builder);

    builder.push_statement(statement);

    let module = builder.finish();
    let table = SymbolCollector::new(&module.ast)
        .collect(module.module_id)
        .expect("symbol collection should succeed");

    (table, focus)
}
