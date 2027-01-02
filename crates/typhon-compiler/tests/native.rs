//! Standalone executable requests through the same compiler interface as the CLI.

#[path = "fixtures/program.rs"]
pub mod fixtures;

use fixtures::{ProgramFixture, program};
use typhon_compiler::pipeline::{Artifact, Stage, Target};

#[rstest::rstest]
fn arithmetic_in_module_ir_uses_native_values(
    #[with(include_str!("fixtures/data/integer_locals.ty"))] program: ProgramFixture,
) {
    let ir = program.llvm_ir();

    assert!(ir.contains("add i64 "), "{ir}");
    assert!(ir.contains("sub i64 "), "{ir}");
    assert!(!ir.contains("@typhon_"), "{ir}");
    assert!(!ir.contains("@typhon_main("));
}

#[rstest::rstest]
fn comparison_locals_use_native_module_operations(
    #[with(
        "def main() -> int:\n    x: int = 2\n    ok: bool = x < 3\n    ok = False\n    return x\n"
    )]
    program: ProgramFixture,
) {
    let ir = program.llvm_ir();

    assert!(ir.contains("icmp slt i64 "), "{ir}");
    assert!(!ir.contains("@typhon_lt("), "{ir}");
    assert!(ir.contains("store i1"), "{ir}");

    program.compile(Target::Native { opt_level: 0 }).unwrap();
}

#[rstest::rstest]
fn entry_is_an_ordinary_function_for_module_requests(
    #[with("def main() -> int:\n    return 42\n")] program: ProgramFixture,
) {
    program.assert_module_root();

    let module = program.mir();
    let ir = program.llvm_ir();

    assert_eq!(module.functions.len(), 1);
    assert_eq!(module.functions[0].name, "main");
    assert!(ir.contains("define i64 @main("), "{ir}");
    assert!(!ir.contains("@typhon_main("));
}

#[rstest::rstest]
#[case::library("def answer() -> int:\n    return 42\n")]
#[case::parameters("def main(x: int) -> int:\n    return x\n")]
#[case::wrong_result("def main() -> bool:\n    return True\n")]
#[case::invocation("def main() -> int:\n    return 42\n\nmain()\n")]
fn entry_required_only_for_native_output(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    program.compile(Target::Check).expect("valid module");

    let errors = program.compile(Target::Native { opt_level: 0 }).unwrap_err();

    assert_eq!(errors[0].stage, Stage::Analysis, "{source}: {errors:?}");
    assert!(errors[0].span.is_some());
}

#[rstest::rstest]
#[case::uninitialized_join(
    "def main() -> int:\n    x: int\n    y = 1\n    if y > 0:\n        x = 42\n    return x\n"
)]
#[case::invalid_skipped_arm(
    "def main() -> int:\n    x = 0\n    if x:\n        return missing\n    return 42\n"
)]
#[case::integer_from_none("def main() -> None:\n    return 1\n")]
#[case::none_from_integer("def main() -> int:\n    return None\n")]
#[case::async_entry("async def main() -> int:\n    return 42\n")]
#[case::decorated_entry("@decorate\ndef main() -> int:\n    return 42\n")]
#[case::decorated_helper(
    "@decorate\ndef other() -> int:\n    return 1\n\ndef main() -> int:\n    return 42\n"
)]
#[case::generator("def main() -> int:\n    return 42\n    yield 1\n")]
fn invalid_entries_never_emit_objects(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    let errors = program.compile(Target::Native { opt_level: 0 }).unwrap_err();

    assert!(matches!(errors[0].stage, Stage::Parsing | Stage::Analysis), "{source}: {errors:?}");
    assert!(errors[0].span.is_some());
}

#[rstest::rstest]
fn mixed_module_keeps_function_signatures_across_optimization(
    #[values(0, 1, 2, 3)] opt_level: u8,
    #[with(include_str!("fixtures/data/mixed_representations.ty"))] program: ProgramFixture,
) {
    let Artifact::LlvmIr(ir) = program.compile(Target::LlvmIr { opt_level }).unwrap() else {
        panic!("expected module IR");
    };

    assert!(ir.contains("define i64 @first()"), "{ir}");
    assert!(ir.contains("define ptr @negate(ptr"), "{ir}");
    assert!(ir.contains("call ptr @typhon_sub("), "{ir}");
    assert!(ir.contains("define ptr @folded()"), "{ir}");
    assert!(ir.contains("define {} @empty()"), "{ir}");
    assert!(ir.contains("define ptr @discard(ptr"), "{ir}");
    assert!(ir.contains("call ptr @typhon_none_get()"), "{ir}");
    assert!(ir.contains("define i64 @last()"), "{ir}");
    assert!(ir.contains("ret i64 -2"), "{ir}");
    assert!(!ir.contains("@main("), "{ir}");
}

#[rstest::rstest]
#[case::bare_return("def main() -> None:\n    return\n")]
#[case::explicit_none("def main() -> None:\n    return None\n")]
#[case::fallthrough("def main() -> None:\n    pass\n")]
#[case::positive("def main() -> int:\n    return 42\n")]
#[case::unary_plus("def main() -> int:\n    return +42\n")]
#[case::negative("def main() -> int:\n    return -1\n")]
#[case::none_with_local("def main() -> None:\n    x: int = 3\n    x = x - 1\n")]
#[case::typed_locals(include_str!("fixtures/data/integer_locals.ty"))]
#[case::inferred("def main() -> int:\n    x = 40\n    x = x + 2\n    return x\n")]
#[case::delayed("def main() -> int:\n    x: int\n    x = -42\n    return -x\n")]
#[case::branch_join(include_str!("fixtures/data/conditional_locals.ty"))]
#[case::untaken_overflow(
    "def main() -> int:\n    x = 0\n    if x != 0:\n        return 9223372036854775807 + 1\n    return 42\n"
)]
#[case::none_join("def main() -> None:\n    x = 3\n    if x > 2:\n        return\n    x = 42\n")]
#[case::short_circuit(
    "def main() -> int:\n    x = 1\n    if x > 0 and x < 42:\n        return 42\n    return 1\n"
)]
#[case::second_function("def other() -> int:\n    return 7\n\ndef main() -> int:\n    return 8\n")]
fn native_object(#[case] source: &'static str, #[with(source)] program: ProgramFixture) {
    for opt_level in 0..=3 {
        let artifact = program.compile(Target::Native { opt_level }).unwrap();

        assert!(matches!(artifact, Artifact::Native(_)), "{source}");
    }
}

#[rstest::rstest]
#[case::bare_return("def main() -> None:\n    return\n")]
#[case::explicit_none("def main() -> None:\n    return None\n")]
#[case::fallthrough("def main() -> None:\n    pass\n")]
fn none_remains_a_value_in_module_ir(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    let ir = program.llvm_ir();

    assert!(ir.contains("define {} @main("), "{source}: {ir}");
    assert!(ir.contains("ret {} zeroinitializer"), "{ir}");
    assert!(!ir.contains("@typhon_none_get("), "{ir}");
    assert!(!ir.contains("@typhon_main("));
}

#[rstest::rstest]
#[case::while_loop(
    "def main() -> int:\n    x = 3\n    while x:\n        x = x - 1\n    return x\n"
)]
#[case::acyclic_else(
    "def main() -> int:\n    x = 0\n    while x:\n        break\n    else:\n        x = 42\n    return x\n"
)]
fn rejects_native_loops_before_lowering(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    program.compile(Target::Check).expect("valid loop");

    let errors = program.compile(Target::Native { opt_level: 0 }).unwrap_err();

    assert_eq!(errors[0].stage, Stage::Analysis, "{source}: {errors:?}");
    assert!(errors[0].message.contains("while"));
    assert_eq!(errors[0].span.unwrap().start, source.find("while").unwrap());
}

#[rstest::rstest]
#[case::skipped_multiply(
    "def main() -> int:\n    x = 0\n    if x:\n        return x * 3\n    return x\n"
)]
fn rejects_unsupported_native_operations(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    let errors = program.compile(Target::Native { opt_level: 0 }).unwrap_err();

    assert_eq!(errors[0].stage, Stage::Codegen, "{source}: {errors:?}");
    assert!(errors[0].message.contains("native"));
}

#[rstest::rstest]
fn union_entry_reports_unsupported_native_result(
    #[with("def main() -> int | None:\n    return 42\n")] program: ProgramFixture,
) {
    program.compile(Target::Check).expect("valid union annotation");

    let errors = program.compile(Target::Native { opt_level: 0 }).unwrap_err();

    assert!(errors[0].message.contains("union"), "{errors:?}");
    assert!(errors[0].span.is_some());
}

#[rstest::rstest]
#[case::addition("def main() -> int:\n    return 9223372036854775807 + 1\n")]
#[case::compensated("def main() -> int:\n    return 9223372036854775807 + 1 - 1\n")]
#[case::subtraction("def main() -> int:\n    return -9223372036854775807 - 1 - 1\n")]
#[case::negation("def main() -> int:\n    x = -9223372036854775807 - 1\n    return -x\n")]
#[case::taken_arm(
    "def main() -> int:\n    x = -1\n    if x < 0:\n        return 9223372036854775807 + 1\n    return 0\n"
)]
#[case::taken_rhs(
    "def main() -> int:\n    x = 0\n    if x or 9223372036854775807 + 1:\n        return 1\n    return 0\n"
)]
#[case::after_join(
    "def main() -> int:\n    x = 0\n    if x:\n        x = 1\n    else:\n        x = 9223372036854775807\n    return x + 1\n"
)]
#[case::overwritten(
    "def main() -> int:\n    x: int = 9223372036854775807\n    x = x + 1\n    x = 42\n    return x\n"
)]
fn unsupported_arithmetic_is_not_wrapped(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    let errors = program.compile(Target::Native { opt_level: 3 }).unwrap_err();

    assert_eq!(errors[0].stage, Stage::Codegen, "{source}: {errors:?}");
    assert!(errors[0].message.contains("native"));
    assert!(errors[0].message.contains("overflow"), "{errors:?}");
    assert!(errors[0].span.is_some());
}
