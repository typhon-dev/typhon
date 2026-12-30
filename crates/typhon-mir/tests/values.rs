//! Function-local definition and operand invariants, independent of SSA construction.

use typhon_mir::block::BasicBlock;
use typhon_mir::instr::{BasicBlockId, MirConst, MirInstr, MirOp, Terminator, ValueId};
use typhon_mir::types::MirType;
use typhon_mir::validation::{self, ValueError};

#[test]
fn calls_distinguish_void_from_none() {
    let callee = ValueId(0);
    let effect = MirInstr::effect(MirOp::Call { callee, args: vec![], ty: MirType::Void });
    let value =
        MirInstr::value(ValueId(1), MirOp::Call { callee, args: vec![], ty: MirType::None });

    assert_eq!(effect.result(), None);
    assert_eq!(value.result(), Some(ValueId(1)));
}

#[test]
#[should_panic(expected = "effect cannot define a result ID")]
fn effects_cannot_define_values() {
    let _invalid = MirInstr::value(ValueId(0), MirOp::DecRef(ValueId(1)));
}

#[test]
fn references_require_unique_definitions_across_blocks() {
    let first = ValueId(42);
    let second = ValueId(u32::MAX);
    let mut blocks = [
        BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![MirInstr::value(first, MirOp::Const(MirConst::Int(1)))],
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
            terminator: Terminator::Branch(BasicBlockId(1)),
        },
        BasicBlock {
            id: BasicBlockId(1),
            instrs: vec![],
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
            terminator: Terminator::Return(Some(second)),
        },
    ];

    assert_eq!(validation::validate_values(&blocks), Err(ValueError::Missing(second)));

    blocks[1].instrs.push(MirInstr::value(second, MirOp::Phi {
        incoming: vec![(BasicBlockId(0), first)],
        ty: MirType::Int,
    }));

    let definitions = validation::validate_values(&blocks).unwrap();

    assert_eq!(definitions[&first], 0);
    assert_eq!(definitions[&second], 1);

    blocks[1].instrs.push(MirInstr::value(first, MirOp::Const(MirConst::Int(2))));

    assert_eq!(validation::validate_values(&blocks), Err(ValueError::Duplicate(first)));

    blocks[1].instrs.pop();
    blocks[0].instrs.clear();

    assert_eq!(validation::validate_values(&blocks), Err(ValueError::Missing(first)));

    blocks[1].instrs[0] = MirInstr::effect(MirOp::IncRef(first));
    blocks[1].terminator = Terminator::Return(None);

    assert_eq!(validation::validate_values(&blocks), Err(ValueError::Missing(first)));
}

#[test]
#[should_panic(expected = "value-producing operation requires a result ID")]
fn results_cannot_be_omitted() {
    let _invalid = MirInstr::effect(MirOp::Const(MirConst::None));
}
