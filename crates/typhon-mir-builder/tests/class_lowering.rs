//! Class lowering from direct AST inputs.

#[path = "fixtures/classes.rs"]
pub mod fixtures;

use fixtures::{ClassAstFixture, class_ast};
use typhon_mir::instr::MirOp;

#[rstest::rstest]
fn lowers_annotated_field_once(mut class_ast: ClassAstFixture) {
    let module = class_ast.annotated_field().unwrap();
    let fields = &module.types[0].fields;
    let instructions = &module.functions[0].blocks[0].instrs;
    let stores = instructions
        .iter()
        .filter(|inst| matches!(inst.op(), MirOp::SetAttr { attr, .. } if attr == "value"))
        .count();

    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].name, "value");
    assert_eq!(stores, 1);
    assert!(
        !instructions
            .iter()
            .any(|inst| matches!(inst.op(), MirOp::LoadGlobal { name, .. } if name == "int"))
    );
}

#[rstest::rstest]
#[case::initializer("__init__")]
#[case::addition("add")]
#[case::multiplication("multiply")]
fn lowers_class_with_methods(mut class_ast: ClassAstFixture, #[case] method_name: &str) {
    let result = class_ast.calculator();

    assert!(result.is_ok(), "Failed to lower class with methods: {:?}", result.err());

    let module = result.unwrap();

    assert_eq!(module.types.len(), 1);

    let class = &module.types[0];

    assert_eq!(class.name, "Calculator");
    assert_eq!(class.methods.len(), 3, "Expected 3 methods");

    let method = class.methods.iter().find(|method| method.name == method_name);

    assert!(method.is_some(), "Should have {method_name} method");
    assert!(
        method.unwrap().function_name.starts_with("Calculator__"),
        "Method {method_name} should be mangled with class name"
    );
}

#[rstest::rstest]
fn lowers_class_with_private_methods(mut class_ast: ClassAstFixture) {
    let result = class_ast.secret_keeper();

    assert!(result.is_ok(), "Failed to lower class with private methods: {:?}", result.err());

    let module = result.unwrap();

    assert_eq!(module.types.len(), 1);

    let class = &module.types[0];
    let private_method = class.methods.iter().find(|m| m.name == "_get_secret");

    assert!(private_method.is_some(), "Should have _get_secret method");
    assert!(private_method.unwrap().is_private, "_get_secret should be marked as private");

    let public_method = class.methods.iter().find(|m| m.name == "reveal");

    assert!(public_method.is_some(), "Should have reveal method");
    assert!(!public_method.unwrap().is_private, "reveal should not be marked as private");
}

#[rstest::rstest]
fn lowers_empty_class(mut class_ast: ClassAstFixture) {
    let result = class_ast.empty();

    assert!(result.is_ok(), "Failed to lower empty class: {:?}", result.err());

    let module = result.unwrap();

    assert_eq!(module.types.len(), 1);

    let class = &module.types[0];

    assert_eq!(class.name, "Empty");
    assert_eq!(class.fields.len(), 0, "Empty class should have no fields");
    assert_eq!(class.methods.len(), 0, "Empty class should have no methods");
}

#[rstest::rstest]
fn lowers_simple_class_with_fields(mut class_ast: ClassAstFixture) {
    let result = class_ast.point();

    assert!(result.is_ok(), "Failed to lower simple class: {:?}", result.err());

    let module = result.unwrap();

    assert_eq!(module.types.len(), 1, "Expected 1 class type");

    let class = &module.types[0];

    assert_eq!(class.name, "Point", "Class name mismatch");
    assert_eq!(class.fields.len(), 2, "Expected 2 fields");
    assert_eq!(class.fields[0].name, "x", "First field should be 'x'");
    assert_eq!(class.fields[1].name, "y", "Second field should be 'y'");
    assert_eq!(class.methods.len(), 1, "Expected 1 method");
    assert_eq!(class.methods[0].name, "__init__", "Method should be __init__");
    assert!(class.initializer.is_some(), "Initializer should be set");
}
