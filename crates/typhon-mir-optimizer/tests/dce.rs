//! Tests for dead code elimination optimization pass.
#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{FunctionCounts, OptimizationFixture, optimization};
use typhon_mir::block::BasicBlock;
use typhon_mir::instr::{BasicBlockId, BinOpKind, MirConst, MirInstr, MirOp, Terminator, ValueId};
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
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))),
        MirInstr::value(ValueId(2), MirOp::BinOp {
            op: BinOpKind::Add,
            lhs: ValueId(0),
            rhs: ValueId(1),
            ty: MirType::Int,
        }),
        MirInstr::value(ValueId(3), MirOp::Const(MirConst::Int(3))),
        MirInstr::value(ValueId(4), MirOp::BinOp {
            op: BinOpKind::Mul,
            lhs: ValueId(2),
            rhs: ValueId(3),
            ty: MirType::Int,
        }),
        MirInstr::value(ValueId(5), MirOp::Const(MirConst::Int(4))),
        MirInstr::value(ValueId(6), MirOp::BinOp {
            op: BinOpKind::Sub,
            lhs: ValueId(4),
            rhs: ValueId(5),
            ty: MirType::Int,
        }),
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
    let instrs = vec![MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1)))];
    let mut func = optimization.create_function_with_instrs("test_dead_branch", instrs);

    // Manually add an unreachable block
    func.blocks.push(BasicBlock {
        id: BasicBlockId(1),
        instrs: vec![MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(999)))],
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
    // Both resultless and unused value-producing calls remain roots.
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(42))),
        MirInstr::effect(MirOp::Call { callee: ValueId(0), args: vec![], ty: MirType::Void }),
        MirInstr::effect(MirOp::MethodCall {
            object: ValueId(0),
            method: "update".to_string(),
            args: vec![],
            ty: MirType::Void,
        }),
        MirInstr::value(ValueId(52), MirOp::Call {
            callee: ValueId(0),
            args: vec![],
            ty: MirType::None,
        }),
        MirInstr::value(ValueId(6), MirOp::MethodCall {
            object: ValueId(0),
            method: "start".to_string(),
            args: vec![],
            ty: MirType::None,
        }),
    ];
    let mut func = optimization.create_function_with_instrs("test_side_effects", instrs);

    assert_eq!(DeadCodeEliminator::new().eliminate_dead_code(&mut func), (0, 0));
    assert_eq!(func.blocks[0].instrs[1].result(), None);
    assert_eq!(func.blocks[0].instrs[2].result(), None);
    assert_eq!(func.blocks[0].instrs[3].result(), Some(ValueId(52)));
    assert_eq!(func.blocks[0].instrs[4].result(), Some(ValueId(6)));
    assert_eq!(func.count_instrs(), 5);
}

#[rstest::rstest]
fn test_returned_expression_keeps_transitive_operands(optimization: OptimizationFixture) {
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(99))),
        MirInstr::value(ValueId(42), MirOp::Const(MirConst::Int(2))),
        MirInstr::value(ValueId(2), MirOp::Const(MirConst::Int(3))),
        MirInstr::value(ValueId(19), MirOp::BinOp {
            op: BinOpKind::Add,
            lhs: ValueId(42),
            rhs: ValueId(2),
            ty: MirType::Int,
        }),
    ];
    let mut func = optimization.create_function_with_instrs_and_terminator(
        "returned_sum",
        instrs,
        Terminator::Branch(BasicBlockId(7)),
    );

    func.return_type = MirType::Int;
    func.blocks.push(BasicBlock {
        id: BasicBlockId(7),
        instrs: vec![],
        terminator: Terminator::Return(Some(ValueId(19))),
        landing_pad: None,
        predecessors: vec![],
        successors: vec![],
    });

    let mut eliminator = DeadCodeEliminator::new();

    assert_eq!(eliminator.eliminate_dead_code(&mut func), (0, 1));
    assert_eq!(eliminator.eliminate_dead_code(&mut func), (0, 0));
    assert_eq!(func.blocks[0].instrs.iter().filter_map(MirInstr::result).collect::<Vec<_>>(), [
        ValueId(42),
        ValueId(2),
        ValueId(19)
    ]);
}

#[rstest::rstest]
fn test_unreachable_predecessor_is_removed_from_live_phi(optimization: OptimizationFixture) {
    let entry = BasicBlockId(0);
    let dead = BasicBlockId(8);
    let join = BasicBlockId(3);
    let mut func = optimization.integer_function(vec![
        BasicBlock {
            id: entry,
            instrs: vec![MirInstr::value(ValueId(41), MirOp::Const(MirConst::Int(1)))],
            terminator: Terminator::Branch(join),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![join],
        },
        BasicBlock {
            id: dead,
            instrs: vec![MirInstr::value(ValueId(13), MirOp::Const(MirConst::Int(2)))],
            terminator: Terminator::Branch(join),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![join],
        },
        BasicBlock {
            id: join,
            instrs: vec![MirInstr::value(ValueId(5), MirOp::Phi {
                incoming: vec![(dead, ValueId(13)), (entry, ValueId(41))],
                ty: MirType::Int,
            })],
            terminator: Terminator::Return(Some(ValueId(5))),
            landing_pad: None,
            predecessors: vec![dead, entry],
            successors: vec![],
        },
    ]);
    let mut pass = DeadCodeEliminator::new();

    assert_eq!(pass.eliminate_dead_code(&mut func), (1, 0));

    let block = &func.blocks[1];
    let expected = [(entry, ValueId(41))];

    assert_eq!(block.predecessors, [entry]);
    assert_eq!(block.instrs[0].result(), Some(ValueId(5)));
    assert!(matches!(block.instrs[0].op(), MirOp::Phi { incoming, .. } if incoming == &expected));
    assert_eq!(pass.eliminate_dead_code(&mut func), (0, 0));
}

#[rstest::rstest]
fn test_unused_computation(optimization: OptimizationFixture) {
    // Create: x = 2 + 3 (but x is never used)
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
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))),
        MirInstr::value(ValueId(2), MirOp::Phi {
            incoming: vec![(BasicBlockId(0), ValueId(0)), (BasicBlockId(0), ValueId(1))],
            ty: MirType::Int,
        }),
    ];
    let mut func = optimization.create_function_with_instrs("test_unused_phi", instrs);
    let initial_count = func.count_instrs();
    let mut eliminator = DeadCodeEliminator::new();
    let (blocks_removed, instrs_removed) = eliminator.eliminate_dead_code(&mut func);

    // Should remove the unused phi node
    assert!(instrs_removed > 0 || blocks_removed > 0, "should remove unused phi nodes");

    let final_count = func.count_instrs();

    assert!(final_count <= initial_count, "instruction count should not increase");
}
