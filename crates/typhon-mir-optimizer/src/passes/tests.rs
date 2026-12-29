//! SSA phi-insertion and variable-renaming unit tests.
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MIRFunction, MIRLocal};
use typhon_mir::instr::{MIRConst, Terminator, ValueID};
use typhon_mir::types::MIRType;
use typhon_source::types::Span;

use super::*;
use crate::fixtures::renamer;

const FIRST_LOCAL: LocalID = LocalID(0);

fn create_test_local(name: &str, ty: MIRType) -> MIRLocal {
    MIRLocal { name: Some(name.to_string()), ty, mutable: true }
}

#[test]
fn test_compute_definitions_multiple_blocks() {
    let func = MIRFunction {
        name: "test".to_string(),
        params: vec![],
        return_type: MIRType::Int,
        locals: vec![create_test_local("x", MIRType::Int)],
        blocks: vec![
            BasicBlock {
                id: BasicBlockID(0),
                instrs: vec![MIRInstr::Const(MIRConst::Int(1)), MIRInstr::Store {
                    local: FIRST_LOCAL,
                    value: ValueID(0),
                }],
                terminator: Terminator::Branch(BasicBlockID(1)),
                landing_pad: None,
                predecessors: vec![],
                successors: vec![BasicBlockID(1)],
            },
            BasicBlock {
                id: BasicBlockID(1),
                instrs: vec![MIRInstr::Const(MIRConst::Int(2)), MIRInstr::Store {
                    local: FIRST_LOCAL,
                    value: ValueID(1),
                }],
                terminator: Terminator::Return(None),
                landing_pad: None,
                predecessors: vec![BasicBlockID(0)],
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
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockID(0)));
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockID(1)));
}

#[test]
fn test_compute_definitions_simple() {
    let func = MIRFunction {
        name: "test".to_string(),
        params: vec![],
        return_type: MIRType::Int,
        locals: vec![create_test_local("x", MIRType::Int)],
        blocks: vec![BasicBlock {
            id: BasicBlockID(0),
            instrs: vec![MIRInstr::Const(MIRConst::Int(1)), MIRInstr::Store {
                local: FIRST_LOCAL,
                value: ValueID(0),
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
    assert!(defs[&FIRST_LOCAL].contains(&BasicBlockID(0)));
}

#[rstest::rstest]
fn test_stack_snapshot_restore(mut renamer: VariableRenamer) {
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
fn test_value_generation(mut renamer: VariableRenamer) {
    let v1 = renamer.new_value();
    let v2 = renamer.new_value();
    let v3 = renamer.new_value();

    assert_eq!(v1, ValueID(0));
    assert_eq!(v2, ValueID(1));
    assert_eq!(v3, ValueID(2));
}

#[rstest::rstest]
fn test_value_stack(mut renamer: VariableRenamer) {
    let v1 = renamer.new_value();
    let v2 = renamer.new_value();

    renamer.push_value(FIRST_LOCAL, v1);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v1));

    renamer.push_value(FIRST_LOCAL, v2);

    assert_eq!(renamer.top_value(FIRST_LOCAL), Some(&v2));
}
