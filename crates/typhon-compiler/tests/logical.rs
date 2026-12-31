//! Python operand selection across static analysis, control flow and verified LLVM IR.

#[path = "fixtures/program.rs"]
pub mod fixtures;

use fixtures::{ProgramFixture, program};
use typhon_compiler::pipeline::{Artifact, Stage, Target};
use typhon_mir::instr::{MirConst, MirOp, Terminator};

#[rstest::rstest]
#[case::and_stops_at_false("def f() -> bool:\n    return False and True and 1\n", false)]
#[case::or_stops_at_true("def f() -> bool:\n    return True or False or 1\n", true)]
fn constant_chain(
    #[case] source: &'static str,
    #[case] expected: bool,
    #[with(source)] program: ProgramFixture,
) {
    let ir = program.llvm_ir();

    assert!(ir.contains(&format!("ret i1 {expected}")), "{source}: {ir}");
    assert!(!ir.contains("call ptr @typhon_int_new"));
}

#[rstest::rstest]
fn exhaustive_arms(
    #[with(include_str!("fixtures/data/terminated_arms.ty"))] program: ProgramFixture,
) {
    let ir = program.llvm_ir();

    assert!(ir.contains("call ptr @typhon_int_new(i64 1)"));
    assert!(ir.contains("call ptr @typhon_int_new(i64 2)"));
    assert!(!ir.contains("call ptr @typhon_int_new(i64 3)"));
}

#[rstest::rstest]
#[case::and_rhs(1, true, false)]
#[case::or_rhs(2, false, false)]
#[case::and_lhs(3, true, true)]
#[case::or_lhs(4, false, true)]
fn guarded_call(
    #[case] index: usize,
    #[case] conjunction: bool,
    #[case] first: bool,
    #[with(include_str!("fixtures/data/guarded_call.ty"))] program: ProgramFixture,
) {
    let module = program.mir();
    let blocks = &module.functions[index].blocks;
    let entry = &blocks[0];
    let Terminator::CondBranch { condition, then_block, else_block } = entry.terminator else {
        panic!("expected a guarded call: {blocks:?}");
    };
    let calls: Vec<_> = blocks
        .iter()
        .flat_map(|block| {
            block.instrs.iter().filter_map(|instr| {
                matches!(instr.op(), MirOp::Call { .. }).then_some((block.id, instr.result()))
            })
        })
        .collect();
    let [(call_block, Some(call))] = calls.as_slice() else {
        panic!("expected a single call: {calls:?}")
    };
    let (rhs, short) =
        if conjunction { (then_block, else_block) } else { (else_block, then_block) };
    let join = &blocks[short.0 as usize];
    let right = &blocks[rhs.0 as usize];
    let MirOp::Phi { incoming, .. } = join.instrs[0].op() else {
        panic!("expected selected operand: {join:?}");
    };
    let last = right.instrs.last().unwrap().result().unwrap();

    assert_eq!(*call_block, if first { entry.id } else { rhs });
    assert_eq!(*call, if first { condition } else { last });
    assert!(matches!(right.terminator, Terminator::Branch(id) if id == join.id));
    assert_eq!(incoming, &[(entry.id, condition), (rhs, last)]);
    assert!(
        matches!(join.terminator, Terminator::Return(value) if value == join.instrs[0].result())
    );
}

#[rstest::rstest]
#[case::and_keeps_zero("def f() -> int:\n    return 0 and 99\n", 0)]
#[case::and_returns_last("def f() -> int:\n    return 2 and 3\n", 3)]
#[case::or_preserves_integer("def f() -> int:\n    return 1 or 2.5\n", 1)]
#[case::or_skips_empty_string("def f() -> int:\n    return '' or 42\n", 42)]
#[case::or_skips_none("def f() -> int:\n    return None or 42\n", 42)]
fn literal_selection(
    #[case] source: &'static str,
    #[case] expected: i64,
    #[with(source)] program: ProgramFixture,
) {
    let module = program.mir();
    let entry = &module.functions[0].blocks[0];
    let [selected] = entry.instrs.as_slice() else {
        panic!("unexpected operations for {source}: {entry:?}")
    };

    assert!(matches!(selected.op(), MirOp::Const(MirConst::Int(value)) if *value == expected));
    assert!(matches!(entry.terminator, Terminator::Return(value) if value == selected.result()));
    assert!(program.llvm_ir().contains(&format!("call ptr @typhon_int_new(i64 {expected})")));
}

#[rstest::rstest]
fn mixed_representations(
    #[with("def f(x: bool, y: int) -> bool | int:\n    return x or y\n")] program: ProgramFixture,
) {
    program.compile(Target::Check).expect("valid operand selection");

    let errors = program.compile(Target::LlvmIr { opt_level: 0 }).unwrap_err();

    assert!(
        errors
            .iter()
            .any(|error| error.stage == Stage::Codegen && error.message.contains("phi input")),
        "{errors:?}"
    );
}

#[rstest::rstest]
#[case::union_argument(include_str!("fixtures/data/guarded_argument.ty"))]
#[case::union_assignment(include_str!("fixtures/data/guarded_assignment.ty"))]
#[case::none_can_survive_and("def f(x: int | None, y: int) -> int:\n    return x and y\n")]
#[case::and_undefined("def f() -> bool:\n    return False and missing\n")]
#[case::or_invalid("def f() -> bool:\n    return True or (None << 1)\n")]
#[case::invalid_addition("def f() -> bool:\n    return True or (1 + 'x')\n")]
#[case::wrong_return("def f() -> bool:\n    return 1 and 2\n")]
fn rejects_invalid_operands(#[case] source: &'static str, #[with(source)] program: ProgramFixture) {
    let errors = program.compile(Target::Check).unwrap_err();

    assert!(
        errors.iter().any(|error| error.stage == Stage::Analysis && error.span.is_some()),
        "{source}: {errors:?}"
    );
}

#[rstest::rstest]
#[case::none_cannot_survive_or(
    "def f(x: int | None, y: int) -> int:\n    return x or y\n",
    1,
    1,
    1
)]
#[case::mixed_objects("def f(x: int, y: str) -> int | str:\n    return x or y\n", 1, 1, 1)]
#[case::comparisons("def f(x: int, y: int) -> bool:\n    return x > 0 and y > 0\n", 1, 1, 0)]
#[case::and_chain("def f(x: int, y: int, z: int) -> int:\n    return x and y and z\n", 2, 1, 2)]
#[case::or_chain("def f(x: int, y: int, z: int) -> int:\n    return x or y or z\n", 2, 1, 2)]
#[case::nested("def f(x: int, y: int, z: int) -> int:\n    return x or (y and z)\n", 2, 1, 2)]
#[case::typed_guard("def f(x: bool, y: int, z: int) -> int:\n    return x and y or z\n", 2, 1, 1)]
#[case::conditions(include_str!("fixtures/data/logical_conditions.ty"), 6, 0, 0)]
#[case::local(include_str!("fixtures/data/logical_locals.ty"), 2, 1, 0)]
#[case::unreachable_integer("def f(x: bool) -> bool:\n    return x and False and 1\n", 1, 1, 0)]
#[case::discard_guard("def f(x: bool, y: int) -> int:\n    return x and False or y\n", 1, 1, 0)]
fn verifies_control_flow(
    #[case] source: &'static str,
    #[case] tests: usize,
    #[case] joins: usize,
    #[case] truth_calls: usize,
    #[with(source)] program: ProgramFixture,
) {
    program.assert_module_root();

    for opt_level in 0..=3 {
        let Artifact::LlvmIr(ir) = program.compile(Target::LlvmIr { opt_level }).unwrap() else {
            panic!("expected verified IR for {source}")
        };

        assert_eq!(ir.matches("br i1 ").count(), tests, "{ir}");
        assert_eq!(ir.matches(" = phi ").count(), joins, "{ir}");
        assert_eq!(ir.matches("call i1 @typhon_is_truthy").count(), truth_calls, "{ir}");
    }
}
