//! Local declarations across analysis, lowering and module code generation.

#[path = "fixtures/program.rs"]
pub mod fixtures;

use fixtures::{ProgramFixture, program};
use typhon_compiler::pipeline::{Artifact, Stage, Target};
use typhon_mir::instr::{LocalId, MirInstr, MirOp};
use typhon_mir::types::MirType;

#[rstest::rstest]
#[case::parameter("def f(x: int) -> int:\n    return -x\n", 0)]
#[case::local("def f(y: int) -> int:\n    x: int = y\n    return -x\n", 0)]
#[case::expression("def f(x: int) -> int:\n    return -(x + 1)\n", 1)]
fn boxed_integer_negation(
    #[case] source: &'static str,
    #[case] additions: usize,
    #[values(0, 1, 2, 3)] opt_level: u8,
    #[with(source)] program: ProgramFixture,
) {
    let Artifact::LlvmIr(ir) = program.compile(Target::LlvmIr { opt_level }).unwrap() else {
        panic!("expected verified IR for {source}");
    };

    assert_eq!(ir.matches("call ptr @typhon_add(").count(), additions, "{ir}");
    assert_eq!(ir.matches("call ptr @typhon_int_new(i64 0)").count(), 1, "{ir}");
    assert_eq!(ir.matches("call ptr @typhon_sub(").count(), 1, "{ir}");
}

#[rstest::rstest]
#[case::negate("def f() -> int:\n    x: int = -(-9223372036854775807 - 1)\n    return x\n")]
#[case::subtract("def f() -> int:\n    x: int = 0 - (-9223372036854775807 - 1)\n    return x\n")]
fn boxed_overflow_preserves_subtraction(
    #[case] source: &'static str,
    #[values(0, 1, 2, 3)] opt_level: u8,
    #[with(source)] program: ProgramFixture,
) {
    let Artifact::LlvmIr(ir) = program.compile(Target::LlvmIr { opt_level }).unwrap() else {
        panic!("expected verified IR for {source}");
    };
    let subtractions = if opt_level == 0 { 3 } else { 1 };

    assert_eq!(ir.matches("call ptr @typhon_sub(").count(), subtractions, "{ir}");
    assert!(ir.contains("call ptr @typhon_int_new(i64 0)"), "{ir}");

    if opt_level > 0 {
        assert!(ir.contains("call ptr @typhon_int_new(i64 -9223372036854775808)"), "{ir}");
    }
}

#[rstest::rstest]
#[case::uninitialized("def main() -> int:\n    x: int\n    return x\n")]
#[case::break_skips_initialization(
    "def main() -> int:\n    x = 1\n    while x:\n        break\n    else:\n        y = 42\n    return y\n"
)]
#[case::wrong_type("def main() -> int:\n    x: int = 'bad'\n    return x\n")]
fn invalid_local_fails_analysis(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    let errors = program.compile(Target::Mir).unwrap_err();

    assert_eq!(errors[0].stage, Stage::Analysis, "{source}: {errors:?}");
    assert!(errors[0].span.is_some());
}

#[rstest::rstest]
fn module_declaration_is_not_a_local(#[with("x: int = 42\n")] program: ProgramFixture) {
    let errors = program.compile(Target::Mir).unwrap_err();

    assert_eq!(errors[0].stage, Stage::Lowering, "{errors:?}");
}

#[rstest::rstest]
fn negates_proven_integer_local(
    #[values(0, 1, 2, 3)] opt_level: u8,
    #[with("def f() -> int:\n    x: int = 2\n    return -x\n")] program: ProgramFixture,
) {
    let Artifact::LlvmIr(ir) = program.compile(Target::LlvmIr { opt_level }).unwrap() else {
        panic!("expected module IR");
    };

    assert!(ir.contains("define i64 @f()"), "{ir}");
    assert_eq!(ir.matches("sub i64 0, ").count(), 1, "{ir}");
    assert_eq!(ir.matches("load i64").count(), 1, "{ir}");
    assert!(!ir.contains("@typhon_"), "{ir}");
}

#[rstest::rstest]
#[case::delayed("def main() -> int:\n    x: int\n    x = 42\n    return x\n", &["x"], &[0])]
#[case::reassigned(include_str!("fixtures/data/integer_locals.ty"), &["x", "y"], &[0, 1, 0])]
fn typed_local_storage(
    #[case] source: &'static str,
    #[case] names: &[&str],
    #[case] slots: &[u32],
    #[with(source)] program: ProgramFixture,
) {
    program.assert_module_root();

    let module = program.mir();
    let function = &module.functions[0];
    let mut stored = vec![];
    let mut loaded = vec![];

    for instruction in &function.blocks[0].instrs {
        match instruction.op() {
            MirOp::Store { local: LocalId(id), .. } => stored.push(*id),
            MirOp::Load { local: LocalId(id), ty } => {
                assert_eq!(*ty, MirType::Int);

                loaded.push(*id);
            }
            MirOp::BinOp { ty, .. } => assert_eq!(*ty, MirType::Int),
            _ => {}
        }
    }

    let locals = function.locals.iter().filter_map(|slot| slot.name.as_deref()).collect::<Vec<_>>();

    assert_eq!(locals, names);
    assert!(function.locals.iter().all(|slot| slot.ty == MirType::Int && slot.mutable));
    assert_eq!(stored, slots, "{source}");
    assert_eq!(loaded, slots, "{source}");
    assert!(program.llvm_ir().contains("define i64 @main("));
}

#[rstest::rstest]
#[case::exhaustion(
    "def main() -> int:\n    x = 1\n    while x:\n        x = 0\n    else:\n        y = 42\n    return y\n"
)]
#[case::after_continue(
    "def main() -> int:\n    x = 1\n    while x:\n        x = 0\n        continue\n    else:\n        y = 42\n    return y\n"
)]
fn while_else_initializes_local(
    #[case] source: &'static str,
    #[with(source)] program: ProgramFixture,
) {
    let module = program.mir();
    let function = &module.functions[0];
    let slot = function
        .locals
        .iter()
        .position(|local| local.name.as_deref() == Some("y"))
        .expect("the else assignment must define a local");
    let operations = || function.blocks.iter().flat_map(|block| &block.instrs).map(MirInstr::op);

    assert!(
        operations().any(|op| matches!(op, MirOp::Store { local, .. } if local.0 as usize == slot))
    );
    assert!(
        operations().any(|op| matches!(op, MirOp::Load { local, .. } if local.0 as usize == slot))
    );
    assert!(!operations().any(|op| matches!(op, MirOp::LoadGlobal { .. })), "{source}");
    assert!(program.llvm_ir().contains("call ptr @typhon_int_new(i64 42)"));
}
