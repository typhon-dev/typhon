//! Request boundaries and diagnostic provenance.

use std::path::Path;

use crate::pipeline::{Artifact, Request, Stage, Target};

#[test]
fn checking_stops_before_unsupported_module_lowering() {
    let request = Request { path: Path::new("input.ty"), source: "x = 1\n", target: Target::Check };
    let result = request.compile().unwrap();

    assert!(matches!(result.artifact, Artifact::Checked));

    let errors = Request { target: Target::Mir, ..request }.compile().unwrap_err();

    assert_eq!(errors[0].stage, Stage::Lowering);
    assert_eq!(errors[0].span.unwrap().start, 0);
}

#[test]
fn emits_verified_ir_for_a_function() {
    let request = Request {
        path: Path::new("answer.ty"),
        source: "def answer() -> int:\n    return 42\n",
        target: Target::LlvmIr { opt_level: 0 },
    };
    let Artifact::LlvmIr(ir) = request.compile().unwrap().artifact else {
        panic!("expected LLVM IR")
    };

    assert!(ir.contains("define"));
    assert!(ir.contains("@answer("));
}

#[test]
fn returns_owned_mir_without_emitting_ir() {
    let request = Request {
        path: Path::new("example.ty"),
        source: "def answer() -> int:\n    return 42\n",
        target: Target::Mir,
    };
    let Artifact::Mir(module) = request.compile().unwrap().artifact else { panic!("expected MIR") };

    assert_eq!(module.name, "example");
    assert_eq!(module.functions[0].name, "answer");
}

#[rstest::rstest]
#[case::recursive(
    "def countdown(n: int) -> int:\n    if n <= 0:\n        return 0\n    return countdown(n - 1)\n"
)]
#[case::sibling(
    "def answer() -> int:\n    return 42\n\ndef caller() -> int:\n    return answer()\n"
)]
fn accepts_module_calls_through_lowering(#[case] source: &str) {
    let request = Request { path: Path::new("calls.ty"), source, target: Target::Mir };
    let result = request.compile().unwrap();

    assert!(matches!(result.artifact, Artifact::Mir(_)));
}

#[rstest::rstest]
#[case::malformed("def incomplete(\n", Stage::Parsing, "Expected parameter name")]
#[case::unresolved("def bad() -> int:\n    return unknown\n", Stage::Analysis, "Undefined name")]
#[case::wrong_type(
    "def bad() -> int:\n    return \"word\"\n",
    Stage::Analysis,
    "Return type mismatch"
)]
fn frontend_failure_precedes_requested_output(
    #[case] source: &str,
    #[case] stage: Stage,
    #[case] message: &str,
    #[values(
        Target::Check,
        Target::Mir,
        Target::LlvmIr { opt_level: 0 },
        Target::Native { opt_level: 0 }
    )]
    target: Target,
) {
    let request = Request { path: Path::new("bad.ty"), source, target };
    let errors = request.compile().unwrap_err();

    assert_eq!(errors[0].stage, stage);
    assert!(errors[0].span.is_some());
    assert!(errors[0].message.contains(message), "{:?}", errors[0]);
}

#[rstest::rstest]
#[case::package_body("__main__.ty")]
#[case::package_initializer("__init__.ty")]
fn package_modules_are_not_standalone_entries(#[case] path: &str) {
    let request = Request {
        path: Path::new(path),
        source: "def main() -> int:\n    return 42\n",
        target: Target::Native { opt_level: 0 },
    };
    let result = request.compile();

    assert!(result.is_err(), "{path} should not compile as a standalone entry");

    let errors = result.unwrap_err();

    assert_eq!(errors[0].stage, Stage::Analysis);
    assert!(errors[0].message.contains("ordinary .ty file"));
}
