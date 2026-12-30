//! Nested function discovery and capture analysis from direct AST inputs.

#[path = "fixtures/closures.rs"]
pub mod fixtures;

use fixtures::{ClosureAstFixture, closure_ast};

#[rstest::rstest]
fn test_closure_no_captures(mut closure_ast: ClosureAstFixture) {
    let int = closure_ast.variable("int");
    let x = closure_ast.variable("x");
    let one = closure_ast.integer(1);
    let sum = closure_ast.add(x, one);
    let inner = closure_ast.function("inner", &["x"], int, None, sum);
    let result = closure_ast.variable("int");
    let callable = closure_ast.callable(1, result);
    let reference = closure_ast.variable("inner");
    let outer = closure_ast.function("outer", &[], callable, Some(inner), reference);
    let module = closure_ast.lower(outer);
    let function =
        module.functions.iter().find(|f| f.name.contains("inner")).expect("inner function");

    assert!(function.captures.is_empty());
}

#[rstest::rstest]
fn test_closure_with_multiple_captures(mut closure_ast: ClosureAstFixture) {
    let int = closure_ast.variable("int");
    let sum = closure_ast.sum_xyz();
    let add = closure_ast.function("add", &["z"], int, None, sum);
    let result = closure_ast.variable("int");
    let callable = closure_ast.callable(1, result);
    let reference = closure_ast.variable("add");
    let outer = closure_ast.function("make_adder", &["x", "y"], callable, Some(add), reference);
    let module = closure_ast.lower(outer);
    let function =
        module.functions.iter().find(|f| f.name.ends_with("add")).expect("nested add function");
    let names: Vec<_> = function.captures.iter().map(|capture| capture.name.as_str()).collect();

    assert_eq!(names.len(), 2);
    assert!(names.contains(&"x"));
    assert!(names.contains(&"y"));
}

#[rstest::rstest]
fn test_nested_closures(mut closure_ast: ClosureAstFixture) {
    let int = closure_ast.variable("int");
    let sum = closure_ast.sum_xyz();
    let inner = closure_ast.function("inner", &["z"], int, None, sum);
    let result = closure_ast.variable("int");
    let callable = closure_ast.callable(1, result);
    let reference = closure_ast.variable("inner");
    let middle = closure_ast.function("middle", &["y"], callable, Some(inner), reference);
    let result = closure_ast.variable("int");
    let callable = closure_ast.callable(1, result);
    let nested = closure_ast.callable(1, callable);
    let reference = closure_ast.variable("middle");
    let outer = closure_ast.function("outer", &["x"], nested, Some(middle), reference);
    let module = closure_ast.lower(outer);
    let function =
        module.functions.iter().find(|f| f.name.contains("inner")).expect("inner function");
    let names: Vec<_> = function.captures.iter().map(|capture| capture.name.as_str()).collect();

    assert!(module.functions.len() >= 3);
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"x"));
    assert!(names.contains(&"y"));
}

#[rstest::rstest]
fn test_nested_functions(mut closure_ast: ClosureAstFixture) {
    let int = closure_ast.variable("int");
    let x = closure_ast.variable("x");
    let y = closure_ast.variable("y");
    let sum = closure_ast.add(x, y);
    let inner = closure_ast.function("inner", &["y"], int, None, sum);
    let result = closure_ast.variable("int");
    let five = closure_ast.integer(5);
    let call = closure_ast.call("inner", five);
    let outer = closure_ast.function("outer", &["x"], result, Some(inner), call);
    let module = closure_ast.lower(outer);

    assert!(module.functions.len() >= 2);
    assert!(module.functions.iter().any(|f| f.name == "outer"));
    assert!(module.functions.iter().any(|f| f.name.contains("inner")));
}

#[rstest::rstest]
fn test_simple_closure_capture(mut closure_ast: ClosureAstFixture) {
    let int = closure_ast.variable("int");
    let x = closure_ast.variable("x");
    let inner = closure_ast.function("inner", &[], int, None, x);
    let result = closure_ast.variable("int");
    let callable = closure_ast.callable(0, result);
    let reference = closure_ast.variable("inner");
    let outer = closure_ast.function("outer", &["x"], callable, Some(inner), reference);
    let module = closure_ast.lower(outer);
    let function =
        module.functions.iter().find(|f| f.name.contains("inner")).expect("inner function");

    assert!(module.functions.len() >= 2);
    assert!(!function.captures.is_empty());
    assert_eq!(function.captures.len(), 1);
    assert_eq!(function.captures[0].name, "x");
}
