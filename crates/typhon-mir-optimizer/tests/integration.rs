//! Integration tests for the MIR optimizer.
//!
//! These tests verify that optimization passes work correctly end-to-end.
#[path = "fixtures/arithmetic.rs"]
mod fixtures;

use fixtures::mir_function;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MirFunction, MirLocal, MirParam};
use typhon_mir::instr::{
    BasicBlockId,
    BinOpKind,
    LocalId,
    MirConst,
    MirInstr,
    MirOp,
    Terminator,
    ValueId,
};
use typhon_mir::types::MirType;
use typhon_mir_optimizer::analysis::{ControlFlowGraph, DominatorTree};
use typhon_mir_optimizer::config::OptimizerConfig;
use typhon_mir_optimizer::pass_manager::PassManager;
use typhon_mir_optimizer::passes::{ConstantFolder, DeadCodeEliminator, construct_ssa};
use typhon_mir_optimizer::validation::{CfgValidator, SsaValidator};
use typhon_source::types::Span;

#[test]
fn test_constant_folding() {
    let mut func = MirFunction {
        name: "constant_fold_test".to_string(),
        params: vec![],
        return_type: MirType::Int,
        locals: vec![MirLocal {
            name: Some("result".to_string()),
            ty: MirType::Int,
            mutable: false,
        }],
        blocks: vec![BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![
                MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(2))),
                MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(3))),
                MirInstr::value(ValueId(2), MirOp::BinOp {
                    op: BinOpKind::Mul,
                    lhs: ValueId(0),
                    rhs: ValueId(1),
                    ty: MirType::Int,
                }),
                MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(2) }),
            ],
            terminator: Terminator::Return(Some(ValueId(2))),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    };
    let mut pass = ConstantFolder::new();
    let result = pass.fold_constants(&mut func);

    assert_eq!(result, 1);
    assert!(matches!(func.blocks[0].instrs[2].op(), MirOp::Const(MirConst::Int(6))));
}

#[test]
fn test_dead_code_elimination() {
    let mut func = MirFunction {
        name: "dce_test".to_string(),
        params: vec![],
        return_type: MirType::Int,
        locals: vec![
            MirLocal { name: Some("used".to_string()), ty: MirType::Int, mutable: false },
            MirLocal { name: Some("unused".to_string()), ty: MirType::Int, mutable: false },
        ],
        blocks: vec![BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![
                MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(42))),
                MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }),
                MirInstr::value(ValueId(99), MirOp::Const(MirConst::Int(0))), // Unused
                MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(99))),
                MirInstr::effect(MirOp::Store { local: LocalId(1), value: ValueId(1) }),
                MirInstr::value(ValueId(2), MirOp::Load { local: LocalId(0), ty: MirType::Int }),
            ],
            terminator: Terminator::Return(Some(ValueId(2))),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    };
    let mut pass = DeadCodeEliminator::new();
    let result = pass.eliminate_dead_code(&mut func);

    assert_eq!(result, (0, 1));
    assert_eq!(func.blocks[0].instrs.len(), 5);
    assert_eq!(func.blocks[0].instrs.last().unwrap().result(), Some(ValueId(2)));
}

#[test]
fn test_multi_block_cfg() {
    let mut func = MirFunction {
        name: "multi_block".to_string(),
        params: vec![MirParam { name: "cond".to_string(), local: LocalId(0), ty: MirType::Bool }],
        return_type: MirType::Int,
        locals: vec![
            MirLocal { name: Some("cond".to_string()), ty: MirType::Bool, mutable: false },
            MirLocal { name: Some("result".to_string()), ty: MirType::Int, mutable: false },
        ],
        blocks: vec![
            BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![MirInstr::value(ValueId(u32::MAX), MirOp::Load {
                    local: LocalId(0),
                    ty: MirType::Bool,
                })],
                terminator: Terminator::CondBranch {
                    condition: ValueId(u32::MAX),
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
                    MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(1))),
                    MirInstr::effect(MirOp::Store { local: LocalId(1), value: ValueId(1) }),
                ],
                terminator: Terminator::Branch(BasicBlockId(3)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![BasicBlockId(3)],
            },
            BasicBlock {
                id: BasicBlockId(2),
                instrs: vec![
                    MirInstr::value(ValueId(2), MirOp::Const(MirConst::Int(0))),
                    MirInstr::effect(MirOp::Store { local: LocalId(1), value: ValueId(2) }),
                ],
                terminator: Terminator::Branch(BasicBlockId(3)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![BasicBlockId(3)],
            },
            BasicBlock {
                id: BasicBlockId(3),
                instrs: vec![MirInstr::value(ValueId(87), MirOp::Load {
                    local: LocalId(1),
                    ty: MirType::Int,
                })],
                terminator: Terminator::Return(Some(ValueId(87))),
                landing_pad: None,
                predecessors: vec![BasicBlockId(1), BasicBlockId(2)],
                successors: vec![],
            },
        ],
        captures: vec![],
        span: Span::default(),
    };

    // Test CFG construction
    let cfg = ControlFlowGraph::compute(&func);

    assert_eq!(cfg.predecessors(BasicBlockId(3)).len(), 2);
    assert_eq!(cfg.successors(BasicBlockId(0)).len(), 2);

    // Test dominance
    let dom_tree = DominatorTree::compute(&func);

    assert!(dom_tree.dominates(BasicBlockId(0), BasicBlockId(1)));
    assert!(dom_tree.dominates(BasicBlockId(0), BasicBlockId(2)));
    assert!(dom_tree.dominates(BasicBlockId(0), BasicBlockId(3)));

    // Test validation
    assert!(CfgValidator::validate(&func).is_ok());

    construct_ssa(&mut func).unwrap();

    let join = &func.blocks[3].instrs;

    assert_eq!(join[0].result(), Some(ValueId(0)));
    assert!(matches!(join[0].op(), MirOp::Phi { incoming, .. } if incoming.is_empty()));
    assert_eq!(join[1].result(), Some(ValueId(87)));
}

#[rstest::rstest]
fn test_cfg_construction(#[from(mir_function)] sum_of_locals: MirFunction) {
    let cfg = ControlFlowGraph::compute(&sum_of_locals);

    assert_eq!(cfg.predecessors(BasicBlockId(0)).len(), 0);
    assert_eq!(cfg.successors(BasicBlockId(0)).len(), 0);
}

#[rstest::rstest]
fn test_cfg_validation(#[from(mir_function)] sum_of_locals: MirFunction) {
    assert!(CfgValidator::validate(&sum_of_locals).is_ok());
}

#[rstest::rstest]
fn test_dominance_tree(#[from(mir_function)] sum_of_locals: MirFunction) {
    let _cfg = ControlFlowGraph::compute(&sum_of_locals);
    let dom_tree = DominatorTree::compute(&sum_of_locals);

    // Entry block dominates itself
    assert!(dom_tree.dominates(BasicBlockId(0), BasicBlockId(0)));
}

#[rstest::rstest]
fn test_pass_manager(#[from(mir_function)] mut sum_of_locals: MirFunction) {
    // Level 1 enables exactly the constant-folding and DCE passes under test.
    let mut manager = PassManager::new(OptimizerConfig::level1());

    // Run all passes
    let result = manager.run_on_function(&mut sum_of_locals);

    assert!(result.is_ok());
}

#[rstest::rstest]
fn test_ssa_validation(#[from(mir_function)] sum_of_locals: MirFunction) {
    assert!(SsaValidator::validate(&sum_of_locals).is_ok());
}
