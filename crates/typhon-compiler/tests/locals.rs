//! Local declarations across analysis, lowering and module code generation.

#[path = "fixtures/program.rs"]
pub mod fixtures;

use fixtures::{ProgramFixture, program};
use typhon_compiler::pipeline::{Stage, Target};
use typhon_mir::instr::{LocalId, MirOp};
use typhon_mir::types::MirType;

#[rstest::rstest]
#[case::uninitialized("def main() -> int:\n    x: int\n    return x\n")]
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
    assert!(program.llvm_ir().contains("define ptr @main("));
}
