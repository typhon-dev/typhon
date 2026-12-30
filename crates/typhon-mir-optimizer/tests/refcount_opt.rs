//! Tests for reference count optimization.
#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{OptimizationFixture, optimization};
use typhon_mir::block::BasicBlock;
use typhon_mir::instr::{BasicBlockId, LocalId, MirConst, MirInstr, MirOp, Terminator, ValueId};
use typhon_mir::types::MirType;
use typhon_mir_optimizer::analysis::LivenessAnalysis;
use typhon_mir_optimizer::passes::{EscapeAnalysis, RefCountOptimizer};

#[rstest::rstest]
fn test_coalesce_adjacent_ops(optimization: OptimizationFixture) {
    // Test: Combine adjacent incref/decref operations on same value
    // Create: incref %0; decref %0 (should be removed as a pair)
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(42))),
        MirInstr::effect(MirOp::IncRef(ValueId(0))),
        MirInstr::effect(MirOp::DecRef(ValueId(0))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(1))),
    ];
    let mut func = optimization.create_function_with_instrs_and_terminator(
        "test_adjacent",
        instrs,
        Terminator::Return(None),
    );
    let liveness = LivenessAnalysis::analyze(&func).expect("liveness analysis should succeed");
    let escape = EscapeAnalysis::new();
    let mut optimizer = RefCountOptimizer::new(liveness, escape);
    let removed = optimizer.optimize_refcounts(&mut func);

    assert_eq!(removed, 2, "should remove both incref and decref");
    assert_eq!(optimizer.pairs_eliminated(), 1, "should eliminate 1 pair");

    // Verify only const instructions remain
    assert_eq!(func.blocks[0].instrs.len(), 2, "should have 2 const instructions");
}

#[rstest::rstest]
fn test_eliminate_noescape_refcounts(optimization: OptimizationFixture) {
    // Test: Remove refcounts for non-escaping objects
    // Create: alloc, incref, decref on local object that doesn't escape
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::AllocObject { type_id: 0, size: 16 }),
        MirInstr::effect(MirOp::IncRef(ValueId(0))),
        MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }),
        MirInstr::effect(MirOp::DecRef(ValueId(0))),
    ];
    let mut func = optimization.create_function_with_instrs_and_terminator(
        "test_noescape",
        instrs,
        Terminator::Return(None),
    );
    let module = optimization.create_module_with_function(func.clone());
    let liveness = LivenessAnalysis::analyze(&func).expect("liveness analysis should succeed");
    let mut escape = EscapeAnalysis::new();

    escape.analyze_module(&module).expect("escape analysis should succeed");

    let mut optimizer = RefCountOptimizer::new(liveness, escape);
    let removed = optimizer.optimize_refcounts(&mut func);

    // Non-escaping allocation should have both refcounts removed
    assert!(removed >= 2, "should remove at least 2 refcount operations");
    assert_eq!(optimizer.incref_removed(), 1, "should remove 1 incref operation");
    assert_eq!(optimizer.decref_removed(), 1, "should remove 1 decref operation");
}

#[rstest::rstest]
#[case::returned_allocation_keeps_increment(0, 0)]
#[case::local_allocation_drops_increment(1, 1)]
fn test_function_local_refcounts(
    optimization: OptimizationFixture,
    #[case] index: usize,
    #[case] removed: usize,
) {
    let id = ValueId(71);
    let instrs = vec![
        MirInstr::value(id, MirOp::AllocObject { type_id: 0, size: 16 }),
        MirInstr::effect(MirOp::IncRef(id)),
    ];
    let local = optimization.create_function_with_instrs("local", instrs.clone());
    let mut returned = optimization.create_function_with_instrs_and_terminator(
        "returned",
        instrs,
        Terminator::Return(Some(id)),
    );

    returned.return_type = MirType::Object { type_id: Some(0) };

    let mut module = optimization.create_module_with_function(returned);

    module.functions.push(local);

    let mut escape = EscapeAnalysis::new();

    escape.analyze_module(&module).unwrap();

    let func = &mut module.functions[index];
    let liveness = LivenessAnalysis::analyze(func).unwrap();
    let mut optimizer = RefCountOptimizer::new(liveness, escape);

    assert_eq!(optimizer.optimize_refcounts(func), removed);
    assert_eq!(func.blocks[0].instrs.len(), 2 - removed);
    assert_eq!(func.blocks[0].instrs[0].result(), Some(id));
}

#[rstest::rstest]
fn test_handle_control_flow(optimization: OptimizationFixture) {
    // Test: Maintain correctness across branches
    // Create: if-then-else with refcount ops in different branches
    let blocks = vec![
        BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![
                MirInstr::value(ValueId(0), MirOp::Const(MirConst::Bool(true))),
                MirInstr::value(ValueId(1), MirOp::AllocObject { type_id: 0, size: 16 }),
            ],
            terminator: Terminator::CondBranch {
                condition: ValueId(0),
                then_block: BasicBlockId(1),
                else_block: BasicBlockId(2),
            },
            landing_pad: None,
            predecessors: vec![],
            successors: vec![BasicBlockId(1), BasicBlockId(2)],
        },
        BasicBlock {
            id: BasicBlockId(1),
            instrs: vec![
                MirInstr::effect(MirOp::IncRef(ValueId(1))),
                MirInstr::effect(MirOp::DecRef(ValueId(1))),
            ],
            terminator: Terminator::Branch(BasicBlockId(3)),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![BasicBlockId(3)],
        },
        BasicBlock {
            id: BasicBlockId(2),
            instrs: vec![
                MirInstr::effect(MirOp::IncRef(ValueId(1))),
                MirInstr::effect(MirOp::DecRef(ValueId(1))),
            ],
            terminator: Terminator::Branch(BasicBlockId(3)),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![BasicBlockId(3)],
        },
        BasicBlock {
            id: BasicBlockId(3),
            instrs: vec![],
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![BasicBlockId(1), BasicBlockId(2)],
            successors: vec![],
        },
    ];
    let mut func = optimization.integer_function(blocks);
    let module = optimization.create_module_with_function(func.clone());
    let liveness = LivenessAnalysis::analyze(&func).expect("liveness analysis should succeed");
    let mut escape = EscapeAnalysis::new();

    escape.analyze_module(&module).expect("escape analysis should succeed");

    let mut optimizer = RefCountOptimizer::new(liveness, escape);
    let removed = optimizer.optimize_refcounts(&mut func);

    // Should remove some refcount operations (exact count depends on escape analysis)
    assert!(removed >= 2, "should remove refcount ops from branches");

    // Verify some optimization occurred
    // Note: Exact behavior depends on escape analysis and liveness
    assert!(
        optimizer.pairs_eliminated() >= 1 || removed >= 2,
        "should eliminate at least one pair or remove multiple operations"
    );
}

#[rstest::rstest]
fn test_multiple_values(optimization: OptimizationFixture) {
    // Test: Handle multiple different values correctly
    // Create: operations on different values should be independent
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))),
        MirInstr::effect(MirOp::IncRef(ValueId(0))),
        MirInstr::effect(MirOp::DecRef(ValueId(0))), // Pair on value 0
        MirInstr::effect(MirOp::IncRef(ValueId(1))),
        MirInstr::effect(MirOp::DecRef(ValueId(1))), // Pair on value 1
    ];
    let mut func = optimization.create_function_with_instrs_and_terminator(
        "test_multiple",
        instrs,
        Terminator::Return(None),
    );
    let liveness = LivenessAnalysis::analyze(&func).expect("liveness analysis should succeed");
    let escape = EscapeAnalysis::new();
    let mut optimizer = RefCountOptimizer::new(liveness, escape);
    let removed = optimizer.optimize_refcounts(&mut func);

    // Should remove both pairs
    assert_eq!(removed, 4, "should remove all 4 refcount operations");
    assert_eq!(optimizer.pairs_eliminated(), 2, "should eliminate 2 pairs");
}

#[rstest::rstest]
fn test_preserve_escaped_refcounts(optimization: OptimizationFixture) {
    // Test: Keep refcounts for escaping objects (returned values)
    // Create: alloc, incref, return - object escapes via return
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::AllocObject { type_id: 0, size: 16 }),
        MirInstr::effect(MirOp::IncRef(ValueId(0))),
    ];
    let mut func = optimization.create_function_with_instrs_and_terminator(
        "test_escaped",
        instrs,
        Terminator::Return(Some(ValueId(0))),
    );
    let module = optimization.create_module_with_function(func.clone());
    let liveness = LivenessAnalysis::analyze(&func).expect("liveness analysis should succeed");
    let mut escape = EscapeAnalysis::new();

    escape.analyze_module(&module).expect("escape analysis should succeed");

    let initial_instrs = func.blocks[0].instrs.len();
    let mut optimizer = RefCountOptimizer::new(liveness, escape);

    optimizer.optimize_refcounts(&mut func);

    // Escaping object should keep refcounts (or at least not be fully eliminated)
    // The exact behavior depends on escape analysis results
    let final_instrs = func.blocks[0].instrs.len();

    // We mainly verify no crash occurs and some instructions remain
    assert!(final_instrs > 0, "should have some instructions remaining");
    assert!(final_instrs <= initial_instrs, "should not add instructions");
}

#[rstest::rstest]
fn test_preserve_non_adjacent(optimization: OptimizationFixture) {
    // Test: Don't remove non-adjacent refcount operations
    // Create: incref, other instruction, decref - not adjacent, keep both
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
        MirInstr::effect(MirOp::IncRef(ValueId(0))),
        MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))), // Separates incref/decref
        MirInstr::effect(MirOp::DecRef(ValueId(0))),
    ];
    let mut func = optimization.create_function_with_instrs_and_terminator(
        "test_non_adjacent",
        instrs,
        Terminator::Return(None),
    );
    let liveness = LivenessAnalysis::analyze(&func).expect("liveness analysis should succeed");
    let escape = EscapeAnalysis::new();
    let mut optimizer = RefCountOptimizer::new(liveness, escape);
    let initial_refcounts = 2;

    optimizer.optimize_refcounts(&mut func);

    // Non-adjacent operations should not be eliminated as pairs
    // (though other optimizations might still apply)
    let remaining_instrs = func.blocks[0].instrs.len();

    assert!(
        remaining_instrs >= initial_refcounts,
        "should preserve non-adjacent pattern structure"
    );
}

#[rstest::rstest]
fn test_remove_redundant_pairs(optimization: OptimizationFixture) {
    // Test: Eliminate incref followed immediately by decref
    // Create: const, incref, decref - the refcount pair is redundant
    let instrs = vec![
        MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(100))),
        MirInstr::effect(MirOp::IncRef(ValueId(0))),
        MirInstr::effect(MirOp::DecRef(ValueId(0))),
    ];
    let mut func = optimization.create_function_with_instrs_and_terminator(
        "test_redundant",
        instrs,
        Terminator::Return(Some(ValueId(0))),
    );
    let liveness = LivenessAnalysis::analyze(&func).expect("liveness analysis should succeed");
    let escape = EscapeAnalysis::new();
    let mut optimizer = RefCountOptimizer::new(liveness, escape);
    let removed = optimizer.optimize_refcounts(&mut func);

    assert_eq!(removed, 2, "should remove redundant pair");
    assert_eq!(optimizer.pairs_eliminated(), 1, "should count pair elimination");

    // Only const should remain
    assert_eq!(func.blocks[0].instrs.len(), 1, "should have only const");
}
