//! SSA phi-insertion and variable-renaming unit tests.
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MirFunction, MirLocal};
use typhon_mir::instr::{MirConst, Terminator, ValueId};

use super::*;
use crate::fixtures::{mir_function, mir_local, variable_renamer};

const FIRST_LOCAL: LocalId = LocalId(0);

#[rstest::rstest]
fn test_compute_definitions_multiple_blocks(
    #[from(mir_function)] mut func: MirFunction,
    mir_local: MirLocal,
) {
    func.locals.push(mir_local);
    func.blocks = vec![
        BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![
                MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
                MirInstr::effect(MirOp::Store { local: FIRST_LOCAL, value: ValueId(0) }),
            ],
            terminator: Terminator::Branch(BasicBlockId(1)),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![BasicBlockId(1)],
        },
        BasicBlock {
            id: BasicBlockId(1),
            instrs: vec![
                MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))),
                MirInstr::effect(MirOp::Store { local: FIRST_LOCAL, value: ValueId(1) }),
            ],
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![BasicBlockId(0)],
            successors: vec![],
        },
    ];

    let defs = compute_definitions(&func);

    assert_eq!(defs.len(), 1);
    assert!(defs.contains_key(&FIRST_LOCAL));
    assert_eq!(defs[&FIRST_LOCAL].len(), 2);
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockId(0)));
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockId(1)));
}

#[rstest::rstest]
fn test_compute_definitions_simple(
    #[from(mir_function)] mut func: MirFunction,
    mir_local: MirLocal,
) {
    func.locals.push(mir_local);
    func.blocks = vec![BasicBlock {
        id: BasicBlockId(0),
        instrs: vec![
            MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
            MirInstr::effect(MirOp::Store { local: FIRST_LOCAL, value: ValueId(0) }),
        ],
        terminator: Terminator::Return(None),
        landing_pad: None,
        predecessors: vec![],
        successors: vec![],
    }];

    let defs = compute_definitions(&func);

    assert_eq!(defs.len(), 1);
    assert!(defs.contains_key(&FIRST_LOCAL));
    assert_eq!(defs[&FIRST_LOCAL].len(), 1);
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockId(0)));
}

#[rstest::rstest]
fn test_stack_snapshot_restore(#[from(variable_renamer)] mut renamer: VariableRenamer) {
    let v1 = ValueId(42);

    renamer.push_value(FIRST_LOCAL, v1);

    let snapshot = renamer.snapshot_stacks();
    let v2 = ValueId(7);

    renamer.push_value(FIRST_LOCAL, v2);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v2));

    renamer.restore_stacks(snapshot);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v1));
}

#[rstest::rstest]
fn test_value_generation(mir_function: MirFunction) {
    let mut ids = fresh_value_ids(&mir_function);

    assert_eq!(ids.next(), Some(ValueId(0)));
    assert_eq!(ids.next(), Some(ValueId(1)));
    assert_eq!(ids.next(), Some(ValueId(2)));
}

#[rstest::rstest]
fn test_value_generation_reserves_dangling_operands(#[from(mir_function)] mut func: MirFunction) {
    func.blocks.push(BasicBlock {
        id: BasicBlockId(0),
        instrs: vec![
            MirInstr::value(ValueId(u32::MAX), MirOp::Const(MirConst::Int(42))),
            MirInstr::effect(MirOp::IncRef(ValueId(0))),
            MirInstr::value(ValueId(3), MirOp::Const(MirConst::Int(7))),
        ],
        terminator: Terminator::Return(Some(ValueId(1))),
        landing_pad: None,
        predecessors: vec![],
        successors: vec![],
    });

    let mut ids = fresh_value_ids(&func);

    assert_eq!(ids.next(), Some(ValueId(2)));
    assert_eq!(ids.next(), Some(ValueId(4)));
}

#[rstest::rstest]
fn test_value_stack(#[from(variable_renamer)] mut renamer: VariableRenamer) {
    let v1 = ValueId(42);
    let v2 = ValueId(7);

    renamer.push_value(FIRST_LOCAL, v1);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v1));

    renamer.push_value(FIRST_LOCAL, v2);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v2));
}
