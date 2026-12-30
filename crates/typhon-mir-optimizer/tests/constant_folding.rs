//! Tests for constant folding optimization pass.
#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{FunctionCounts, OptimizationFixture, optimization};
use typhon_mir::block::BasicBlock;
use typhon_mir::instr::{BasicBlockId, BinOpKind, MirConst, MirInstr, MirOp, Terminator, ValueId};
use typhon_mir::types::MirType;
use typhon_mir_optimizer::passes::ConstantFolder;

#[rstest::rstest]
fn test_arithmetic_folding(optimization: OptimizationFixture) {
    // Create: 2 + 3 (as BinOp with constant operands)
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(2))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(3))),
        MirInstr::value(ValueId(2), MirOp::BinOp {
            op: BinOpKind::Add,
            lhs: ValueId(0),
            rhs: ValueId(1),
            ty: MirType::Int,
        }),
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
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(5))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(3))),
        MirInstr::value(ValueId(2), MirOp::BinOp {
            op: BinOpKind::Gt,
            lhs: ValueId(0),
            rhs: ValueId(1),
            ty: MirType::Bool,
        }),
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
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(10))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(5))),
        MirInstr::value(ValueId(2), MirOp::BinOp {
            op: BinOpKind::Mul,
            lhs: ValueId(0),
            rhs: ValueId(1),
            ty: MirType::Int,
        }),
        MirInstr::value(ValueId(3), MirOp::Const(MirConst::Int(2))),
        MirInstr::value(ValueId(4), MirOp::BinOp {
            op: BinOpKind::Div,
            lhs: ValueId(2), // Result of previous BinOp
            rhs: ValueId(3),
            ty: MirType::Int,
        }),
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
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Bool(true))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Bool(false))),
        MirInstr::value(ValueId(2), MirOp::BinOp {
            op: BinOpKind::And,
            lhs: ValueId(0),
            rhs: ValueId(1),
            ty: MirType::Bool,
        }),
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
fn test_sparse_results_survive_folding_across_effects(optimization: OptimizationFixture) {
    let instrs = vec![
        MirInstr::value(ValueId(91), MirOp::Const(MirConst::Int(7))),
        MirInstr::effect(MirOp::StoreGlobal { name: "saved".to_string(), value: ValueId(91) }),
        MirInstr::value(ValueId(8), MirOp::Const(MirConst::Int(6))),
        MirInstr::value(ValueId(31), MirOp::BinOp {
            op: BinOpKind::Mul,
            lhs: ValueId(91),
            rhs: ValueId(8),
            ty: MirType::Int,
        }),
    ];
    let mut func = optimization.create_function_with_instrs("sparse", instrs);
    let mut folder = ConstantFolder::new();

    assert_eq!(folder.fold_constants(&mut func), 1);
    assert_eq!(folder.fold_constants(&mut func), 0);

    let folded = &func.blocks[0].instrs[3];

    assert_eq!(folded.result(), Some(ValueId(31)));
    assert!(matches!(folded.op(), MirOp::Const(MirConst::Int(42))));
}

#[rstest::rstest]
fn test_string_concat(optimization: OptimizationFixture) {
    // Create: "hello" + " world"
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Str("hello".to_string()))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Str(" world".to_string()))),
        MirInstr::value(ValueId(2), MirOp::BinOp {
            op: BinOpKind::Add,
            lhs: ValueId(0),
            rhs: ValueId(1),
            ty: MirType::Str,
        }),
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

#[rstest::rstest]
fn test_use_precedes_dominating_constants_in_storage(optimization: OptimizationFixture) {
    let mut func = optimization.integer_function(vec![
        BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![],
            terminator: Terminator::Branch(BasicBlockId(9)),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![BasicBlockId(9)],
        },
        BasicBlock {
            id: BasicBlockId(4),
            instrs: vec![MirInstr::value(ValueId(7), MirOp::BinOp {
                op: BinOpKind::Add,
                lhs: ValueId(50),
                rhs: ValueId(50),
                ty: MirType::Int,
            })],
            terminator: Terminator::Return(Some(ValueId(7))),
            landing_pad: None,
            predecessors: vec![BasicBlockId(9)],
            successors: vec![],
        },
        BasicBlock {
            id: BasicBlockId(9),
            instrs: vec![MirInstr::value(ValueId(50), MirOp::Const(MirConst::Int(21)))],
            terminator: Terminator::Branch(BasicBlockId(4)),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![BasicBlockId(4)],
        },
    ]);

    assert_eq!(ConstantFolder::new().fold_constants(&mut func), 1);

    let result = &func.blocks[1].instrs[0];

    assert_eq!(result.result(), Some(ValueId(7)));
    assert!(matches!(result.op(), MirOp::Const(MirConst::Int(42))));
}
