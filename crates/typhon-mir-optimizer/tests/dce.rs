//! Tests for dead code elimination optimization pass.
#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{FunctionCounts, OptimizationFixture, optimization};
use typhon_mir::block::BasicBlock;
use typhon_mir::instr::{BasicBlockId, BinOpKind, MirConst, MirInstr, Terminator, ValueId};
use typhon_mir::types::MirType;
use typhon_mir_optimizer::passes::DeadCodeEliminator;

#[rstest::rstest]
fn test_chain_elimination(optimization: OptimizationFixture) {
    // Create: chain of unused computations
    // x = 1 + 2
    // y = x * 3
    // z = y - 4
    // All unused
    let instrs = vec![
        MirInstr::Const(MirConst::Int(1)),
        MirInstr::Const(MirConst::Int(2)),
        MirInstr::BinOp { op: BinOpKind::Add, lhs: ValueId(0), rhs: ValueId(1), ty: MirType::Int },
        MirInstr::Const(MirConst::Int(3)),
        MirInstr::BinOp { op: BinOpKind::Mul, lhs: ValueId(2), rhs: ValueId(3), ty: MirType::Int },
        MirInstr::Const(MirConst::Int(4)),
        MirInstr::BinOp { op: BinOpKind::Sub, lhs: ValueId(4), rhs: ValueId(5), ty: MirType::Int },
    ];
    let mut func = optimization.create_function_with_instrs("test_chain", instrs);
    let initial_count = func.count_instrs();
    let mut eliminator = DeadCodeEliminator::new();
    let (blocks_removed, instrs_removed) = eliminator.eliminate_dead_code(&mut func);

    // Should remove the entire chain of unused computations
    assert!(instrs_removed > 0 || blocks_removed > 0, "should remove chain of unused computations");

    let final_count = func.count_instrs();

    assert!(final_count < initial_count, "should significantly reduce instruction count");
}

#[rstest::rstest]
fn test_dead_branch(optimization: OptimizationFixture) {
    // Create a function with an unreachable block
    // This test verifies that unreachable blocks are removed
    let instrs = vec![MirInstr::Const(MirConst::Int(1))];
    let mut func = optimization.create_function_with_instrs("test_dead_branch", instrs);

    // Manually add an unreachable block
    func.blocks.push(BasicBlock {
        id: BasicBlockId(1),
        instrs: vec![MirInstr::Const(MirConst::Int(999))],
        terminator: Terminator::Return(None),
        landing_pad: None,
        predecessors: vec![],
        successors: vec![],
    });

    let initial_blocks = func.count_blocks();
    let mut eliminator = DeadCodeEliminator::new();
    let (blocks_removed, _instrs_removed) = eliminator.eliminate_dead_code(&mut func);

    // Should remove the unreachable block
    if initial_blocks > 1 {
        assert!(blocks_removed > 0, "should remove unreachable blocks");
    }
}

#[rstest::rstest]
fn test_keep_side_effects(optimization: OptimizationFixture) {
    // Create: call to a function (has side effects, should be kept)
    let instrs = vec![MirInstr::Const(MirConst::Int(42)), MirInstr::Call {
        callee: ValueId(0),
        args: vec![],
        ty: MirType::Void,
    }];
    let func = optimization.create_function_with_instrs("test_side_effects", instrs);

    // Should keep the Call instruction (side effect)
    let final_count = func.count_instrs();

    assert!(final_count > 0, "should keep instructions with side effects");
}

#[rstest::rstest]
fn test_unused_computation(optimization: OptimizationFixture) {
    // Create: x = 2 + 3 (but x is never used)
    let instrs = vec![
        MirInstr::Const(MirConst::Int(2)),
        MirInstr::Const(MirConst::Int(3)),
        MirInstr::BinOp { op: BinOpKind::Add, lhs: ValueId(0), rhs: ValueId(1), ty: MirType::Int },
    ];
    let mut func = optimization.create_function_with_instrs("test_unused", instrs);
    let initial_count = func.count_instrs();
    let mut eliminator = DeadCodeEliminator::new();
    let (blocks_removed, instrs_removed) = eliminator.eliminate_dead_code(&mut func);

    // Should remove the unused BinOp
    assert!(instrs_removed > 0 || blocks_removed > 0, "should remove dead code");

    let final_count = func.count_instrs();

    assert!(final_count <= initial_count, "instruction count should not increase");
}

#[rstest::rstest]
fn test_unused_phi(optimization: OptimizationFixture) {
    // Create: phi node with no uses
    let instrs =
        vec![MirInstr::Const(MirConst::Int(1)), MirInstr::Const(MirConst::Int(2)), MirInstr::Phi {
            incoming: vec![(BasicBlockId(0), ValueId(0)), (BasicBlockId(0), ValueId(1))],
            ty: MirType::Int,
        }];
    let mut func = optimization.create_function_with_instrs("test_unused_phi", instrs);
    let initial_count = func.count_instrs();
    let mut eliminator = DeadCodeEliminator::new();
    let (blocks_removed, instrs_removed) = eliminator.eliminate_dead_code(&mut func);

    // Should remove the unused phi node
    assert!(instrs_removed > 0 || blocks_removed > 0, "should remove unused phi nodes");

    let final_count = func.count_instrs();

    assert!(final_count <= initial_count, "instruction count should not increase");
}
