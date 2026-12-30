//! Tests for constant folding optimization pass.
#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{FunctionCounts, OptimizationFixture, optimization};
use typhon_mir::instr::{BinOpKind, MirConst, MirInstr, ValueId};
use typhon_mir::types::MirType;
use typhon_mir_optimizer::passes::ConstantFolder;

#[rstest::rstest]
fn test_arithmetic_folding(optimization: OptimizationFixture) {
    // Create: 2 + 3 (as BinOp with constant operands)
    let instrs = vec![
        MirInstr::Const(MirConst::Int(2)),
        MirInstr::Const(MirConst::Int(3)),
        MirInstr::BinOp { op: BinOpKind::Add, lhs: ValueId(0), rhs: ValueId(1), ty: MirType::Int },
    ];
    let mut func = optimization.create_function_with_instrs("test_arithmetic", instrs);
    let mut folder = ConstantFolder::new();
    let constants_folded = folder.fold_constants(&mut func);

    // Should have folded the addition
    assert!(constants_folded > 0, "should fold at least one constant");

    // After folding, we should have constant values
    let const_count = func.count_const_instrs();

    assert!(const_count >= 2, "should have constant values");
}

#[rstest::rstest]
fn test_comparison_folding(optimization: OptimizationFixture) {
    // Create: 5 > 3
    let instrs = vec![
        MirInstr::Const(MirConst::Int(5)),
        MirInstr::Const(MirConst::Int(3)),
        MirInstr::BinOp { op: BinOpKind::Gt, lhs: ValueId(0), rhs: ValueId(1), ty: MirType::Bool },
    ];
    let mut func = optimization.create_function_with_instrs("test_comparison", instrs);
    let mut folder = ConstantFolder::new();
    let constants_folded = folder.fold_constants(&mut func);

    // Should have folded the comparison
    assert!(constants_folded > 0, "should fold at least one constant");

    // After folding, we should have constant values
    let const_count = func.count_const_instrs();

    assert!(const_count >= 2, "should have constant values");
}

#[rstest::rstest]
fn test_constant_propagation(optimization: OptimizationFixture) {
    // Create: 10 * 5  -> should become 50
    //         50 / 2  -> should become 25
    let instrs = vec![
        MirInstr::Const(MirConst::Int(10)),
        MirInstr::Const(MirConst::Int(5)),
        MirInstr::BinOp { op: BinOpKind::Mul, lhs: ValueId(0), rhs: ValueId(1), ty: MirType::Int },
        MirInstr::Const(MirConst::Int(2)),
        MirInstr::BinOp {
            op: BinOpKind::Div,
            lhs: ValueId(2), // Result of previous BinOp
            rhs: ValueId(3),
            ty: MirType::Int,
        },
    ];
    let mut func = optimization.create_function_with_instrs("test_propagation", instrs);
    let mut folder = ConstantFolder::new();
    let constants_folded = folder.fold_constants(&mut func);

    // Should fold multiple constants through propagation
    assert!(constants_folded > 0, "should fold constants");

    // After folding, we should have more constant values
    let const_count = func.count_const_instrs();

    assert!(const_count >= 3, "should have propagated constant values");
}

#[rstest::rstest]
fn test_logical_folding(optimization: OptimizationFixture) {
    // Create: true && false
    let instrs = vec![
        MirInstr::Const(MirConst::Bool(true)),
        MirInstr::Const(MirConst::Bool(false)),
        MirInstr::BinOp { op: BinOpKind::And, lhs: ValueId(0), rhs: ValueId(1), ty: MirType::Bool },
    ];
    let mut func = optimization.create_function_with_instrs("test_logical", instrs);
    let mut folder = ConstantFolder::new();
    let constants_folded = folder.fold_constants(&mut func);

    // Should have folded the logical operation
    assert!(constants_folded > 0, "should fold at least one constant");

    // After folding, we should have constant values
    let const_count = func.count_const_instrs();

    assert!(const_count >= 2, "should have constant values");
}

#[rstest::rstest]
fn test_string_concat(optimization: OptimizationFixture) {
    // Create: "hello" + " world"
    let instrs = vec![
        MirInstr::Const(MirConst::Str("hello".to_string())),
        MirInstr::Const(MirConst::Str(" world".to_string())),
        MirInstr::BinOp { op: BinOpKind::Add, lhs: ValueId(0), rhs: ValueId(1), ty: MirType::Str },
    ];
    let mut func = optimization.create_function_with_instrs("test_string_concat", instrs);
    let mut folder = ConstantFolder::new();
    let constants_folded = folder.fold_constants(&mut func);

    // Should have folded the string concatenation
    assert!(constants_folded > 0, "should fold at least one constant");

    // After folding, we should have constant values
    let const_count = func.count_const_instrs();

    assert!(const_count >= 2, "should have constant values");
}
