//! Native entry generation from MIR, without a C harness or a runtime library.

#[path = "fixtures/compilation.rs"]
pub mod mir;

use std::process::Command;

use mir::{MirInputFixture, mir_function, mir_input};
use typhon_codegen_llvm::compilation;
use typhon_mir::function::{MirFunction, MirLocal};
use typhon_mir::instr::{
    BasicBlockId,
    BinOpKind,
    LocalId,
    MirConst,
    MirInstr,
    MirOp,
    Terminator,
    UnOpKind,
    ValueId,
};
use typhon_mir::types::MirType;

#[rstest::rstest]
#[case::sparse_ids(10, 8, 8, true)]
#[case::missing_target(10, 8, 99, false)]
#[case::duplicate_id(10, 10, 10, false)]
#[case::untaken_cycle(10, 8, 10, false)]
fn branch_targets_use_terminators_not_storage_order(
    mir_input: MirInputFixture,
    #[case] alternative: u32,
    #[case] exit: u32,
    #[case] target: u32,
    #[case] supported: bool,
) {
    let mut first = mir_input.create_block(BasicBlockId(3));
    let mut skipped = mir_input.create_block(BasicBlockId(alternative));
    let mut last = mir_input.create_block(BasicBlockId(exit));

    first.instrs.push(MirInstr::value(ValueId(7), MirOp::Const(MirConst::Int(42))));
    first.terminator = Terminator::CondBranch {
        condition: ValueId(7),
        then_block: last.id,
        else_block: skipped.id,
    };
    skipped.terminator = Terminator::Branch(BasicBlockId(target));
    last.terminator = Terminator::Return(Some(ValueId(7)));

    let function = mir_input.function("select", MirType::Int, vec![first, last, skipped]);
    let object = compilation::compile_native(&function, 0);

    assert_eq!(object.is_ok(), supported, "{object:?}");
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[rstest::rstest]
#[case::zero(0, 0)]
#[case::positive(42, 42)]
#[case::negative(-1, 255)]
#[case::wide(4_294_967_301, 5)]
fn entry_calls_selected_function(
    #[case] value: i64,
    #[case] expected: i32,
    #[from(mir_function)]
    #[with("selected", Some(value))]
    function: MirFunction,
) {
    let directory = tempfile::tempdir().unwrap();
    let executable = directory.path().join("native program");
    let object = compilation::compile_native(&function, 0).unwrap();

    object.link(&executable).unwrap();

    let output = Command::new(executable).output().unwrap();

    assert_eq!(output.status.code(), Some(expected), "entry returned {value}");
    assert_eq!(output.stdout, b"");
    assert_eq!(output.stderr, b"");
}

#[rstest::rstest]
#[case::add(i64::MAX - 1, BinOpKind::Add, true)]
#[case::overflow(i64::MAX, BinOpKind::Add, false)]
#[case::subtract(i64::MIN + 1, BinOpKind::Sub, true)]
#[case::underflow(i64::MIN, BinOpKind::Sub, false)]
fn integer_bounds_in_unused_operations(
    #[case] initial: i64,
    #[case] op: BinOpKind,
    #[case] supported: bool,
    #[from(mir_function)]
    #[with("bounds", Some(initial))]
    mut function: MirFunction,
) {
    let block = &mut function.blocks[0];

    block.instrs.push(MirInstr::value(ValueId(5), MirOp::Const(MirConst::Int(1))));
    block.instrs.push(MirInstr::value(ValueId(9), MirOp::BinOp {
        lhs: ValueId(0),
        op,
        rhs: ValueId(5),
        ty: MirType::Int,
    }));

    // The function still returns the initial value, not the arithmetic result.
    let object = compilation::compile_native(&function, 3);

    assert_eq!(object.is_ok(), supported, "{initial} {op:?} 1: {object:?}");

    if let Err(error) = object {
        assert!(error.to_string().contains("overflow"), "{error}");
    }
}

#[rstest::rstest]
fn invalid_entry_signature(#[from(mir_function)] function: MirFunction) {
    assert!(compilation::compile_native(&function, 0).is_err());
}

#[rstest::rstest]
#[case::uninitialized(0, MirType::Int, MirType::Int, None)]
#[case::missing_slot(1, MirType::Int, MirType::Int, Some(0))]
#[case::wrong_slot_type(0, MirType::Bool, MirType::Int, Some(0))]
#[case::wrong_load_type(0, MirType::Int, MirType::Bool, Some(0))]
#[case::forward_reference(0, MirType::Int, MirType::Int, Some(2))]
fn invalid_local_access(
    #[case] index: u32,
    #[case] ty: MirType,
    #[case] load_type: MirType,
    #[case] stored: Option<u32>,
    #[from(mir_function)]
    #[with("invalid", Some(1))]
    mut function: MirFunction,
) {
    function.locals.push(MirLocal { mutable: true, name: None, ty });

    let local = LocalId(index);
    let block = &mut function.blocks[0];

    if let Some(id) = stored {
        block.instrs.push(MirInstr::effect(MirOp::Store { local, value: ValueId(id) }));
    }

    block.instrs.push(MirInstr::value(ValueId(2), MirOp::Load { local, ty: load_type }));
    block.terminator = Terminator::Return(Some(ValueId(2)));

    assert!(compilation::compile_native(&function, 0).is_err());
}

#[rstest::rstest]
fn load_keeps_its_value_after_a_store(
    #[from(mir_function)]
    #[with("snapshot", Some(41))]
    mut function: MirFunction,
) {
    function.locals.push(MirLocal { mutable: true, name: None, ty: MirType::Int });

    let local = LocalId(0);
    let block = &mut function.blocks[0];

    block.instrs.extend([
        MirInstr::effect(MirOp::Store { local, value: ValueId(0) }),
        MirInstr::value(ValueId(8), MirOp::Load { local, ty: MirType::Int }),
        MirInstr::value(ValueId(4), MirOp::Const(MirConst::Int(i64::MAX))),
        MirInstr::effect(MirOp::Store { local, value: ValueId(4) }),
        MirInstr::value(ValueId(3), MirOp::Const(MirConst::Int(1))),
        MirInstr::value(ValueId(5), MirOp::BinOp {
            lhs: ValueId(8),
            op: BinOpKind::Add,
            rhs: ValueId(3),
            ty: MirType::Int,
        }),
    ]);
    block.terminator = Terminator::Return(Some(ValueId(5)));

    compilation::compile_native(&function, 0).unwrap();
}

#[rstest::rstest]
fn negation_cannot_wrap(
    #[from(mir_function)]
    #[with("minimum", Some(i64::MIN))]
    mut function: MirFunction,
) {
    let block = &mut function.blocks[0];

    block.instrs.push(MirInstr::value(ValueId(1), MirOp::UnOp {
        operand: ValueId(0),
        op: UnOpKind::Neg,
        ty: MirType::Int,
    }));
    block.terminator = Terminator::Return(Some(ValueId(1)));

    let error = compilation::compile_native(&function, 0).unwrap_err();

    assert!(error.to_string().contains("overflow"), "{error}");
}

#[rstest::rstest]
#[case::none_value(MirType::None, MirConst::None, true)]
#[case::integer_for_none(MirType::None, MirConst::Int(0), false)]
#[case::none_for_integer(MirType::Int, MirConst::None, false)]
fn validates_native_result_type(
    #[case] result: MirType,
    #[case] value: MirConst,
    #[case] supported: bool,
    #[from(mir_function)] mut function: MirFunction,
) {
    function.return_type = result;

    let block = &mut function.blocks[0];

    block.instrs.push(MirInstr::value(ValueId(7), MirOp::Const(value)));
    block.terminator = Terminator::Return(Some(ValueId(7)));

    let object = compilation::compile_native(&function, 0);

    assert_eq!(object.is_ok(), supported, "{object:?}");
}
