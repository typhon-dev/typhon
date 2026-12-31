//! Native entry generation from MIR, without a C harness or a runtime library.

#[path = "fixtures/compilation.rs"]
pub mod mir;

use std::process::Command;

use mir::mir_function;
use typhon_codegen_llvm::compilation;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{MirConst, MirInstr, MirOp, Terminator, UnOpKind, ValueId};
use typhon_mir::types::MirType;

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
fn invalid_entry_signature(#[from(mir_function)] function: MirFunction) {
    assert!(compilation::compile_native(&function, 0).is_err());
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
