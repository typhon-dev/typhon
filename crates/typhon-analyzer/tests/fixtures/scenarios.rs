//! Direct module inputs for collection, resolution and validation.

use crate::fixtures::{AnalyzerAstFixture, AstFixtureBuilder, ReturnAnnotation};

#[derive(Clone, Copy, Debug)]
pub(crate) enum AstScenario {
    AssignmentTarget,
    AssignmentToVariable,
    BreakOutsideLoop,
    Class,
    ClassWithMethod,
    ContinueOutsideLoop,
    DuplicateFunction,
    Fallthrough(ReturnAnnotation),
    ForLoop,
    ForLoopWithBreak,
    ForLoopWithContinue,
    FromImport,
    Function,
    FunctionParameterReference,
    FunctionReference,
    FunctionWithReturn,
    IfElse,
    Import,
    LambdaParameterReference,
    ListComprehension,
    MissingReturn,
    MultipleUndefinedVariables,
    NestedFunctionReference,
    NestedFunctions,
    ReturnOutsideFunction,
    ScopeShadowing,
    SimpleVariable,
    SimpleVariableReference,
    UndefinedVariable,
    WhileLoopWithBreak,
}

impl AstScenario {
    fn assemble(self) -> AnalyzerAstFixture {
        match self {
            Self::AssignmentTarget => Self::assignment_target(),
            Self::AssignmentToVariable => Self::assignment_to_variable(),
            Self::BreakOutsideLoop => Self::break_outside_loop(),
            Self::Class => Self::class(),
            Self::ClassWithMethod => Self::class_with_method(),
            Self::ContinueOutsideLoop => Self::continue_outside_loop(),
            Self::DuplicateFunction => Self::duplicate_function(),
            Self::Fallthrough(annotation) => AnalyzerAstFixture::fallthrough(annotation),
            Self::ForLoop => Self::for_loop(),
            Self::ForLoopWithBreak => Self::for_loop_with_break(),
            Self::ForLoopWithContinue => Self::for_loop_with_continue(),
            Self::FromImport => Self::from_import(),
            Self::Function => Self::function(),
            Self::FunctionParameterReference => Self::function_parameter_reference(),
            Self::FunctionReference => Self::function_reference(),
            Self::FunctionWithReturn => Self::function_with_return(),
            Self::IfElse => Self::if_else(),
            Self::Import => Self::import(),
            Self::LambdaParameterReference => Self::lambda_parameter_reference(),
            Self::ListComprehension => Self::list_comprehension(),
            Self::MissingReturn => Self::missing_return(),
            Self::MultipleUndefinedVariables => Self::multiple_undefined_variables(),
            Self::NestedFunctionReference => Self::nested_function_reference(),
            Self::NestedFunctions => Self::nested_functions(),
            Self::ReturnOutsideFunction => Self::return_outside_function(),
            Self::ScopeShadowing => Self::scope_shadowing(),
            Self::SimpleVariable => Self::simple_variable(),
            Self::SimpleVariableReference => Self::simple_variable_reference(),
            Self::UndefinedVariable => Self::undefined_variable(),
            Self::WhileLoopWithBreak => Self::while_loop_with_break(),
        }
    }

    fn assignment_target() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let assignment = builder.assignment_int("resource", 1);

        builder.push_statement(assignment);

        builder.finish()
    }

    fn assignment_to_variable() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let first = builder.assignment_int("value", 1);
        let second = builder.assignment_int("value", 2);

        builder.push_statement(first);
        builder.push_statement(second);

        builder.finish()
    }

    fn break_outside_loop() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let statement = builder.break_statement();

        builder.push_statement(statement);

        builder.finish()
    }

    fn class() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let body = vec![builder.pass_statement()];
        let class = builder.class_decl("Calculator", body);

        builder.push_statement(class);

        builder.finish()
    }

    fn class_with_method() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let method_body = vec![builder.pass_statement()];
        let method = builder.function_decl("add", &["self", "left", "right"], "None", method_body);
        let class = builder.class_decl("Calculator", vec![method]);

        builder.push_statement(class);

        builder.finish()
    }

    fn continue_outside_loop() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let statement = builder.continue_statement();

        builder.push_statement(statement);

        builder.finish()
    }

    fn duplicate_function() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let first_body = vec![builder.pass_statement()];
        let first_function = builder.function_decl("compute", &[], "None", first_body);
        let second_body = vec![builder.pass_statement()];
        let second_function = builder.function_decl("compute", &[], "None", second_body);

        builder.push_statement(first_function);
        builder.push_statement(second_function);

        builder.finish()
    }

    fn for_loop() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let iterable = builder.assignment_int("items", 0);
        let loop_body = vec![builder.pass_statement()];
        let loop_statement = builder.for_loop("item", "items", loop_body);

        builder.push_statement(iterable);
        builder.push_statement(loop_statement);

        builder.finish()
    }

    fn for_loop_with_break() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let iterable = builder.assignment_int("items", 0);
        let body = vec![builder.break_statement()];
        let loop_statement = builder.for_loop("item", "items", body);

        builder.push_statement(iterable);
        builder.push_statement(loop_statement);

        builder.finish()
    }

    fn for_loop_with_continue() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let iterable = builder.assignment_int("items", 0);
        let body = vec![builder.continue_statement()];
        let loop_statement = builder.for_loop("item", "items", body);

        builder.push_statement(iterable);
        builder.push_statement(loop_statement);

        builder.finish()
    }

    fn from_import() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let import = builder.import_from("os", "path");

        builder.push_statement(import);

        builder.finish()
    }

    fn function() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let left = builder.variable("left");
        let right = builder.variable("right");
        let return_value = builder.binary_add(left, right);
        let function_body = vec![builder.return_node(return_value)];
        let function = builder.function_decl("compute", &["left", "right"], "int", function_body);

        builder.push_statement(function);

        builder.finish()
    }

    fn function_parameter_reference() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let left = builder.variable("left");
        let right = builder.variable("right");
        let sum = builder.binary_add(left, right);
        let body = vec![builder.return_node(sum)];
        let function = builder.function_decl("add", &["left", "right"], "int", body);

        builder.push_statement(function);

        builder.finish()
    }

    fn function_reference() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let body = vec![builder.pass_statement()];
        let function = builder.function_decl("compute", &[], "None", body);
        let assignment = builder.assignment_var("alias", "compute");

        builder.push_statement(function);
        builder.push_statement(assignment);

        builder.finish()
    }

    fn function_with_return() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let value = builder.int_literal(1);
        let body = vec![builder.return_node(value)];
        let function = builder.function_decl("answer", &[], "int", body);

        builder.push_statement(function);

        builder.finish()
    }

    fn if_else() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let then_branch = vec![builder.assignment_int("left", 1)];
        let else_branch = vec![builder.assignment_int("right", 2)];
        let statement = builder.if_else(then_branch, else_branch);

        builder.push_statement(statement);

        builder.finish()
    }

    fn import() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let import = builder.import("os");

        builder.push_statement(import);

        builder.finish()
    }

    fn lambda_parameter_reference() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let body = builder.variable("value");
        let lambda = builder.lambda(&["value"], body);
        let assignment = builder.assignment_node("identity", lambda);

        builder.push_statement(assignment);

        builder.finish()
    }

    fn list_comprehension() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let items = builder.assignment_int("items", 0);
        let comprehension = builder.list_comprehension("item", "item", "items");
        let result = builder.assignment_node("result", comprehension);

        builder.push_statement(items);
        builder.push_statement(result);

        builder.finish()
    }

    fn missing_return() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let body = vec![builder.assignment_int("value", 1)];
        let function = builder.function_decl("answer", &[], "int", body);

        builder.push_statement(function);

        builder.finish()
    }

    fn multiple_undefined_variables() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let left = builder.variable("missing_left");
        let right = builder.variable("missing_right");
        let sum = builder.binary_add(left, right);
        let assignment = builder.assignment_node("result", sum);

        builder.push_statement(assignment);

        builder.finish()
    }

    fn nested_function_reference() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let inner_body = vec![builder.return_var("value")];
        let inner = builder.function_decl("inner", &[], "int", inner_body);
        let outer_body =
            vec![builder.assignment_int("value", 1), inner, builder.return_var("inner")];
        let outer = builder.function_decl("outer", &[], "object", outer_body);

        builder.push_statement(outer);

        builder.finish()
    }

    fn nested_functions() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let inner_body = vec![builder.return_var("value")];
        let inner = builder.function_decl("inner", &[], "int", inner_body);
        let outer_body = vec![builder.assignment_int("value", 1), inner];
        let outer = builder.function_decl("outer", &[], "None", outer_body);

        builder.push_statement(outer);

        builder.finish()
    }

    fn return_outside_function() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let value = builder.int_literal(1);
        let statement = builder.return_node(value);

        builder.push_statement(statement);

        builder.finish()
    }

    fn scope_shadowing() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let outer_assignment = builder.assignment_int("value", 1);
        let body = vec![builder.assignment_int("value", 2), builder.return_var("value")];
        let function = builder.function_decl("read", &[], "int", body);

        builder.push_statement(outer_assignment);
        builder.push_statement(function);

        builder.finish()
    }

    fn simple_variable() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let assignment = builder.assignment_int("x", 42);

        builder.push_statement(assignment);

        builder.finish()
    }

    fn simple_variable_reference() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let first = builder.assignment_int("source", 42);
        let second = builder.assignment_var("target", "source");

        builder.push_statement(first);
        builder.push_statement(second);

        builder.finish()
    }

    fn undefined_variable() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let assignment = builder.assignment_var("target", "missing");

        builder.push_statement(assignment);

        builder.finish()
    }

    fn while_loop_with_break() -> AnalyzerAstFixture {
        let mut builder = AstFixtureBuilder::new();
        let body = vec![builder.break_statement()];
        let loop_statement = builder.while_loop(body);

        builder.push_statement(loop_statement);

        builder.finish()
    }
}

#[rstest::fixture]
pub(crate) fn analyzer_ast(
    #[default(AstScenario::SimpleVariable)] scenario: AstScenario,
) -> AnalyzerAstFixture {
    scenario.assemble()
}
