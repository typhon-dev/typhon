//! SSA phi-insertion and variable-renaming unit tests.
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MirFunction, MirLocal};
use typhon_mir::instr::{MirConst, Terminator, ValueId};
use typhon_mir::types::MirType;
use typhon_source::types::Span;

use super::*;
use crate::fixtures::variable_renamer;

const FIRST_LOCAL: LocalId = LocalId(0);

fn create_test_local(name: &str, ty: MirType) -> MirLocal {
    MirLocal { name: Some(name.to_string()), ty, mutable: true }
}

#[test]
fn test_compute_definitions_multiple_blocks() {
    let func = MirFunction {
        name: "test".to_string(),
        params: vec![],
        return_type: MirType::Int,
        locals: vec![create_test_local("x", MirType::Int)],
        blocks: vec![
            BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![MirInstr::Const(MirConst::Int(1)), MirInstr::Store {
                    local: FIRST_LOCAL,
                    value: ValueId(0),
                }],
                terminator: Terminator::Branch(BasicBlockId(1)),
                landing_pad: None,
                predecessors: vec![],
                successors: vec![BasicBlockId(1)],
            },
            BasicBlock {
                id: BasicBlockId(1),
                instrs: vec![MirInstr::Const(MirConst::Int(2)), MirInstr::Store {
                    local: FIRST_LOCAL,
                    value: ValueId(1),
                }],
                terminator: Terminator::Return(None),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![],
            },
        ],
        captures: vec![],
        span: Span::default(),
    };
    let defs = compute_definitions(&func);

    assert_eq!(defs.len(), 1);
    assert!(defs.contains_key(&FIRST_LOCAL));
    assert_eq!(defs[&FIRST_LOCAL].len(), 2);
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockId(0)));
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockId(1)));
}

#[test]
fn test_compute_definitions_simple() {
    let func = MirFunction {
        name: "test".to_string(),
        params: vec![],
        return_type: MirType::Int,
        locals: vec![create_test_local("x", MirType::Int)],
        blocks: vec![BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![MirInstr::Const(MirConst::Int(1)), MirInstr::Store {
                local: FIRST_LOCAL,
                value: ValueId(0),
            }],
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    };
    let defs = compute_definitions(&func);

    assert_eq!(defs.len(), 1);
    assert!(defs.contains_key(&FIRST_LOCAL));
    assert_eq!(defs[&FIRST_LOCAL].len(), 1);
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockId(0)));
}

#[rstest::rstest]
fn test_stack_snapshot_restore(#[from(variable_renamer)] mut renamer: VariableRenamer) {
    let v1 = renamer.new_value();

    renamer.push_value(FIRST_LOCAL, v1);

    let snapshot = renamer.snapshot_stacks();
    let v2 = renamer.new_value();

    renamer.push_value(FIRST_LOCAL, v2);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v2));

    renamer.restore_stacks(snapshot);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v1));
}

#[rstest::rstest]
fn test_value_generation(#[from(variable_renamer)] mut renamer: VariableRenamer) {
    let v1 = renamer.new_value();
    let v2 = renamer.new_value();
    let v3 = renamer.new_value();

    assert_eq!(v1, ValueId(0));
    assert_eq!(v2, ValueId(1));
    assert_eq!(v3, ValueId(2));
}

#[rstest::rstest]
fn test_value_stack(#[from(variable_renamer)] mut renamer: VariableRenamer) {
    let v1 = renamer.new_value();
    let v2 = renamer.new_value();

    renamer.push_value(FIRST_LOCAL, v1);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v1));

    renamer.push_value(FIRST_LOCAL, v2);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v2));
}
