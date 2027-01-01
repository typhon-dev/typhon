//! Source-to-MIR and verified IR regressions. These tests do not link or run native code.

#[path = "fixtures/program.rs"]
pub mod fixtures;

use fixtures::{ProgramFixture, program};
use typhon_compiler::pipeline::{Artifact, Stage, Target};
use typhon_mir::instr::{MirConst, MirOp, Terminator, ValueId};

#[rstest::rstest]
#[case::break_to_for(
    "def f(items: list[int]) -> None:\n    for y in items:\n        for x in items:\n            break\n        else:\n            break\n        break\n    return\n"
)]
#[case::continue_to_for(
    "def f(items: list[int]) -> None:\n    for y in items:\n        for x in items:\n            break\n        else:\n            continue\n        break\n    return\n"
)]
#[case::break_to_while(
    "def f(items: list[int]) -> None:\n    while items:\n        for x in items:\n            break\n        else:\n            break\n        break\n    return\n"
)]
#[case::continue_to_while(
    "def f(items: list[int]) -> None:\n    while items:\n        for x in items:\n            break\n        else:\n            continue\n        break\n    return\n"
)]
fn accepts_control_in_enclosed_for_else(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    let result = program.compile(Target::Check);

    assert!(matches!(result, Ok(Artifact::Checked)), "{source}: {result:?}");
}

#[rstest::rstest]
fn conditional_branch_targets(
    #[with(include_str!("fixtures/data/max_value.ty"))] program: ProgramFixture,
) {
    let module = program.mir();

    assert_eq!(module.functions.len(), 1);

    let func = &module.functions[0];

    assert_eq!(func.name, "max_value");
    assert_eq!(func.params.len(), 2);
    assert!(func.blocks.len() > 1, "Expected multiple blocks for if/else");
    assert!(func.blocks.iter().any(|block| {
        matches!(block.terminator, Terminator::CondBranch { then_block, else_block, .. } if then_block != else_block)
    }));
}

#[rstest::rstest]
fn consecutive_assignments(
    #[with(include_str!("fixtures/data/calculate.ty"))] program: ProgramFixture,
) {
    let module = program.mir();

    assert_eq!(module.functions.len(), 1);

    let func = &module.functions[0];

    assert_eq!(func.name, "calculate");
    assert_eq!(func.params.len(), 2);
    assert_eq!(
        func.blocks
            .iter()
            .flat_map(|block| &block.instrs)
            .filter(|instr| matches!(instr.op(), MirOp::BinOp { .. }))
            .count(),
        3
    );
}

#[rstest::rstest]
#[case::if_else(include_str!("fixtures/data/max_value.ty"), "max_value", 2, 2)]
#[case::while_loop(include_str!("fixtures/data/count_down.ty"), "count_down", 1, 2)]
#[case::accumulator(include_str!("fixtures/data/sum_to_n.ty"), "sum_to_n", 1, 3)]
#[case::recursive_factorial(include_str!("fixtures/data/factorial.ty"), "factorial", 1, 2)]
#[case::recursive_fibonacci(include_str!("fixtures/data/fibonacci.ty"), "fibonacci", 1, 2)]
fn control_flow_blocks(
    #[case] source: &'static str,
    #[case] name: &str,
    #[case] parameters: usize,
    #[case] minimum_blocks: usize,
    #[with(source)] program: ProgramFixture,
) {
    let module = program.mir();

    assert_eq!(module.functions.len(), 1);

    let function = &module.functions[0];

    assert_eq!(function.name, name);
    assert_eq!(function.params.len(), parameters);
    assert!(function.blocks.len() >= minimum_blocks, "insufficient blocks for {source}");
}

#[rstest::rstest]
fn empty_function(#[with(include_str!("fixtures/data/empty.ty"))] program: ProgramFixture) {
    let module = program.mir();

    assert_eq!(module.functions.len(), 1);

    let func = &module.functions[0];

    assert_eq!(func.name, "empty");
    assert_eq!(func.params.len(), 0);
    assert_eq!(func.blocks.len(), 1);

    let block = &func.blocks[0];

    assert_eq!(block.instrs.len(), 1);
    assert!(matches!(block.instrs[0].op(), MirOp::Const(MirConst::None)));

    let result = block.instrs[0].result();

    assert!(matches!(block.terminator, Terminator::Return(Some(id)) if Some(id) == result));
}

#[rstest::rstest]
fn function_call_tracking(
    #[with(include_str!("fixtures/data/sibling.ty"))] program: ProgramFixture,
) {
    let module = program.mir();

    assert_eq!(module.name, "test_module");
    assert_eq!(module.functions.len(), 2);
    assert_eq!(module.functions[0].name, "helper");
    assert_eq!(module.functions[1].name, "caller");
    assert!(module.value_names.values().any(|name| name == "helper"));
}

#[rstest::rstest]
fn module_initialization(#[with(include_str!("fixtures/data/func.ty"))] program: ProgramFixture) {
    let module = program.mir();

    assert_eq!(module.name, "test_module");
    assert!(!module.functions.is_empty());
    assert!(module.globals.is_empty());
    assert!(module.types.is_empty());
    assert!(module.value_names.is_empty());
}

#[rstest::rstest]
fn multiple_functions_isolation(
    #[from(program)]
    #[with(include_str!("fixtures/data/func1.ty"))]
    first: ProgramFixture,
    #[from(program)]
    #[with(include_str!("fixtures/data/func2.ty"))]
    second: ProgramFixture,
) {
    let module1 = first.mir();
    let module2 = second.mir();

    assert_eq!(module1.functions.len(), 1);
    assert_eq!(module2.functions.len(), 1);
    assert_eq!(module1.functions[0].name, "func1");
    assert_eq!(module2.functions[0].name, "func2");
}

#[rstest::rstest]
fn parser_ast_integration(
    #[with(include_str!("fixtures/data/assignment.ty"))] program: ProgramFixture,
) {
    program.assert_module_root();

    assert_eq!(program.mir().functions.len(), 1);
}

#[rstest::rstest]
fn pipeline_arithmetic_operations(
    #[with(include_str!("fixtures/data/arithmetic.ty"))] program: ProgramFixture,
) {
    let mir_module = program.mir();

    assert_eq!(mir_module.functions.len(), 2);
    assert!(mir_module.functions.iter().any(|f| f.name == "add"));
    assert!(mir_module.functions.iter().any(|f| f.name == "multiply"));

    let llvm_ir = program.llvm_ir();
    let (_, add) = llvm_ir.split_once("@add(").expect("missing add function");
    let (_, multiply) = llvm_ir.split_once("@multiply(").expect("missing multiply function");
    let (add_body, _) = add.split_once('}').unwrap();
    let (multiply_body, _) = multiply.split_once('}').unwrap();

    assert!(add_body.contains("@typhon_add(") || add_body.contains(" add "), "{add_body}");
    assert!(
        multiply_body.contains("@typhon_mul(") || multiply_body.contains(" mul "),
        "{multiply_body}"
    );
}

#[rstest::rstest]
fn pipeline_conditional_control_flow(
    #[with(include_str!("fixtures/data/max_value.ty"))] program: ProgramFixture,
) {
    let mir_module = program.mir();

    assert_eq!(mir_module.functions.len(), 1);
    assert_eq!(mir_module.functions[0].name, "max_value");

    let function = &mir_module.functions[0];

    assert!(function.blocks.len() > 1, "Conditional should create multiple basic blocks");

    let llvm_ir = program.llvm_ir();

    assert!(llvm_ir.contains("max_value"), "LLVM IR should contain 'max_value' function");
    assert!(llvm_ir.contains("br i1 "), "expected a conditional branch: {llvm_ir}");

    let label_count = llvm_ir.matches(':').count();

    assert!(label_count >= 2, "LLVM IR should have multiple basic block labels");
}

#[rstest::rstest]
fn pipeline_empty_module(program: ProgramFixture) {
    let mir_module = program.mir();

    assert_eq!(mir_module.functions.len(), 0);

    let llvm_ir = program.llvm_ir();

    assert!(llvm_ir.starts_with("; ModuleID"), "LLVM IR should have valid module ID");
}

#[rstest::rstest]
fn pipeline_multiple_functions(
    #[with(include_str!("fixtures/data/functions.ty"))] program: ProgramFixture,
) {
    let mir_module = program.mir();

    assert_eq!(mir_module.functions.len(), 3);
    assert_eq!(mir_module.functions[0].name, "func1");
    assert_eq!(mir_module.functions[1].name, "func2");
    assert_eq!(mir_module.functions[2].name, "func3");

    let llvm_ir = program.llvm_ir();

    assert!(llvm_ir.contains("func1"), "LLVM IR should contain 'func1'");
    assert!(llvm_ir.contains("func2"), "LLVM IR should contain 'func2'");
    assert!(llvm_ir.contains("func3"), "LLVM IR should contain 'func3'");

    let def_count = llvm_ir.matches("define").count();

    assert_eq!(def_count, 3, "LLVM IR should have 3 function definitions");
}

#[rstest::rstest]
#[case::elif_first(include_str!("fixtures/data/choose_elif.ty"), &[true], 2)]
#[case::elif_second(include_str!("fixtures/data/choose_elif.ty"), &[false, true], 1)]
#[case::elif_else(include_str!("fixtures/data/choose_elif.ty"), &[false, false], 0)]
#[case::loop_return(include_str!("fixtures/data/choose_loop.ty"), &[true, true], 1)]
#[case::loop_exit(include_str!("fixtures/data/choose_loop.ty"), &[false], 0)]
#[case::loop_back_edge(include_str!("fixtures/data/choose_loop.ty"), &[true, false, true, true], 1)]
#[case::zero_iterations(include_str!("fixtures/data/choose_while_else.ty"), &[false], 42)]
#[case::inner_break(include_str!("fixtures/data/choose_while_else.ty"), &[true, true], 2)]
#[case::outer_break(include_str!("fixtures/data/choose_while_else.ty"), &[true, false, true], 1)]
#[case::outer_continue(include_str!("fixtures/data/choose_while_else.ty"), &[true, false, false, false], 42)]
#[case::nested_then(include_str!("fixtures/data/choose_nested.ty"), &[true, true], 2)]
#[case::nested_else(include_str!("fixtures/data/choose_nested.ty"), &[true, false], 1)]
#[case::outer_else(include_str!("fixtures/data/choose_nested.ty"), &[false], 0)]
#[case::skipped_negation(
    "def choose() -> int:\n    if False:\n        return -(-9223372036854775807 - 1)\n    return 42\n",
    &[],
    42
)]
fn pipeline_nested_returns(
    #[case] source: &'static str,
    #[case] path: &[bool],
    #[case] expected: i64,
    #[values(0, 1, 2, 3)] opt_level: u8,
    #[with(source)] program: ProgramFixture,
) {
    let Artifact::LlvmIr(ir) = program.compile(Target::LlvmIr { opt_level }).unwrap() else {
        panic!("expected verified LLVM IR")
    };
    let body = ir.split_once("@choose(").unwrap().1.split_once('}').unwrap().0;
    let mut choices = path.iter();
    let mut label = "bb0";

    // Follow the selected edges, allowing unconditional jumps between decisions.
    for _ in 0..body.lines().count() {
        let block =
            body.split_once(&format!("\n{label}:")).unwrap().1.split("\n\n").next().unwrap();
        let end = block.lines().last().unwrap().trim();

        if let Some(target) = end.strip_prefix("br label %") {
            label = target;
        } else if end.starts_with("br i1 ") {
            let index = if *choices.next().expect("unexpected branch") { 1 } else { 2 };

            label = end.split(", label %").nth(index).unwrap();
        } else {
            let result = end.strip_prefix("ret ptr ").expect("expected a return");

            assert_eq!(choices.next(), None);
            assert!(
                block.lines().any(|line| line.trim()
                    == format!("{result} = call ptr @typhon_int_new(i64 {expected})")),
                "{ir}"
            );

            return;
        }
    }

    panic!("path never returned for {source}: {ir}");
}

#[rstest::rstest]
fn pipeline_parameters(#[with(include_str!("fixtures/data/greet.ty"))] program: ProgramFixture) {
    let mir_module = program.mir();

    assert_eq!(mir_module.functions.len(), 1);

    let function = &mir_module.functions[0];

    assert_eq!(function.name, "greet");
    assert_eq!(function.params.len(), 2);
    assert!(function.params.iter().any(|p| p.name == "name"));
    assert!(function.params.iter().any(|p| p.name == "age"));

    let llvm_ir = program.llvm_ir();

    assert!(llvm_ir.contains("greet"), "LLVM IR should contain 'greet' function");

    let greet_def_start = llvm_ir.find("define").expect("Should find function definition");
    let greet_def_end =
        llvm_ir[greet_def_start..].find('{').map_or(llvm_ir.len(), |pos| greet_def_start + pos);
    let greet_signature = &llvm_ir[greet_def_start..greet_def_end];

    assert!(greet_signature.contains("greet"), "Function signature should contain function name");
}

#[rstest::rstest]
fn pipeline_simple_return(#[with(include_str!("fixtures/data/main.ty"))] program: ProgramFixture) {
    program.assert_module_root();

    let mir_module = program.mir();

    assert_eq!(mir_module.name, "test_module");
    assert_eq!(mir_module.functions.len(), 1);

    let function = &mir_module.functions[0];

    assert_eq!(function.name, "main");
    assert!(function.params.is_empty());
    assert_eq!(function.blocks.len(), 1);

    let entry = &function.blocks[0];

    assert_eq!(entry.instrs.len(), 1);
    assert_eq!(entry.instrs[0].result(), Some(ValueId(0)));
    assert!(matches!(entry.instrs[0].op(), MirOp::Const(MirConst::Int(42))));
    assert!(matches!(entry.terminator, Terminator::Return(Some(ValueId(0)))));

    let llvm_ir = program.llvm_ir();

    assert!(llvm_ir.starts_with("; ModuleID"), "LLVM IR should start with module ID");
    assert!(llvm_ir.lines().any(|line| line.starts_with("define ") && line.contains("@main()")));

    // Check the returned value, not a particular LLVM temporary name or a runtime declaration.
    let result = llvm_ir
        .lines()
        .find_map(|line| line.trim().strip_suffix(" = call ptr @typhon_int_new(i64 42)"))
        .expect("expected the integer 42 in the generated function");

    assert!(
        llvm_ir.lines().any(|line| line.trim().strip_prefix("ret ptr ") == Some(result)),
        "{llvm_ir}"
    );
}

#[rstest::rstest]
fn pipeline_with_local_variables(
    #[with(include_str!("fixtures/data/calculate.ty"))] program: ProgramFixture,
) {
    let mir_module = program.mir();

    assert_eq!(mir_module.functions.len(), 1);

    let function = &mir_module.functions[0];

    assert_eq!(function.name, "calculate");
    assert!(!function.locals.is_empty(), "Function should have local variables");

    let llvm_ir = program.llvm_ir();

    assert!(llvm_ir.contains("calculate"), "LLVM IR should contain 'calculate' function");
    assert!(
        llvm_ir.contains("alloca") || llvm_ir.contains("store") || llvm_ir.contains("load"),
        "LLVM IR should contain memory operations for local variables"
    );
}

#[rstest::rstest]
fn preserves_independent_fallthrough_error(
    #[with("def f(x: int) -> int:\n    while x:\n        break\n    else:\n        continue\n")]
    program: ProgramFixture,
) {
    let errors = program.compile(Target::Check).unwrap_err();

    assert!(errors.iter().any(|error| error.message.contains("'continue' statement outside loop")));
    assert!(errors.iter().any(|error| error.message.contains("missing return")), "{errors:?}");
}

#[rstest::rstest]
#[case::break_without_outer_loop(
    "def f(x: int) -> int:\n    while x:\n        break\n    else:\n        break\n    return x\n",
    "break"
)]
#[case::continue_without_outer_loop(
    "def f(x: int) -> None:\n    while x:\n        break\n    else:\n        continue\n",
    "continue"
)]
#[case::for_break_none(
    "def f(items: list[int]) -> None:\n    for x in items:\n        break\n    else:\n        break\n    return\n",
    "break"
)]
#[case::for_continue_none(
    "def f(items: list[int]) -> None:\n    for x in items:\n        break\n    else:\n        continue\n    return\n",
    "continue"
)]
#[case::for_break_int(
    "def f(items: list[int]) -> int:\n    for x in items:\n        break\n    else:\n        break\n    return 1\n",
    "break"
)]
#[case::for_continue_int(
    "def f(items: list[int]) -> int:\n    for x in items:\n        break\n    else:\n        continue\n    return 1\n",
    "continue"
)]
#[case::break_after_both_loops(
    "def f(items: list[int]) -> None:\n    for x in items:\n        break\n    else:\n        while items:\n            break\n        else:\n            break\n    return\n",
    "break"
)]
#[case::continue_after_both_loops(
    "def f(items: list[int]) -> None:\n    for x in items:\n        break\n    else:\n        while items:\n            break\n        else:\n            continue\n    return\n",
    "continue"
)]
fn rejects_control_in_loop_else(
    #[case] source: &'static str,
    #[case] keyword: &str,
    #[with(source)] program: ProgramFixture,
) {
    let errors = program.compile(Target::Check).unwrap_err();

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].stage, Stage::Analysis);
    assert_eq!(errors[0].message, format!("'{keyword}' statement outside loop"));
    assert_eq!(errors[0].span.unwrap().start, source.rfind(keyword).unwrap());
}

// These are current limitations, not language rules. Promote each input as support lands.
#[rstest::rstest]
#[case::empty_class(include_str!("fixtures/data/empty_class.ty"), Stage::Lowering, "unsupported AST node: Declaration")]
#[case::class_fields(include_str!("fixtures/data/point.ty"), Stage::Lowering, "unsupported AST node: Declaration")]
#[case::private_method(include_str!("fixtures/data/private.ty"), Stage::Analysis, "no attribute 'secret'")]
#[case::class_methods(include_str!("fixtures/data/calculator.ty"), Stage::Analysis, "no attribute 'value'")]
#[case::no_captures(include_str!("fixtures/data/no_captures.ty"), Stage::Analysis, "'inner' used before assignment")]
#[case::single_capture(include_str!("fixtures/data/capture.ty"), Stage::Analysis, "'x' used before assignment")]
#[case::multiple_captures(include_str!("fixtures/data/multiple_captures.ty"), Stage::Analysis, "'y' used before assignment")]
#[case::nested_closures(include_str!("fixtures/data/nested_closures.ty"), Stage::Analysis, "'middle' used before assignment")]
#[case::nested_call(include_str!("fixtures/data/nested.ty"), Stage::Analysis, "'inner' used before assignment")]
fn reports_unsupported_programs(
    #[case] source: &'static str,
    #[case] stage: Stage,
    #[case] message: &str,
    #[with(source)] program: ProgramFixture,
) {
    let errors = program.compile(Target::Mir).unwrap_err();

    assert!(
        errors.iter().any(|error| error.stage == stage
            && error.message.contains(message)
            && error.span.is_some()),
        "unexpected diagnostics for {source}: {errors:?}"
    );
}

#[rstest::rstest]
#[case::addition(include_str!("fixtures/data/add.ty"), "add")]
#[case::alternative_names(include_str!("fixtures/data/add_xy.ty"), "add")]
#[case::typed_parameters(include_str!("fixtures/data/typed_add.ty"), "typed_add")]
#[case::local_variables(include_str!("fixtures/data/calculate.ty"), "calculate")]
fn two_parameter_signature(
    #[case] source: &'static str,
    #[case] name: &str,
    #[with(source)] program: ProgramFixture,
) {
    let module = program.mir();

    assert_eq!(module.name, "test_module");
    assert_eq!(module.functions.len(), 1);
    assert_eq!(module.functions[0].name, name);
    assert_eq!(module.functions[0].params.len(), 2, "wrong signature for {source}");
}
