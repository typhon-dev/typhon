//! Single-block integer arithmetic for optimizer and validation tests.
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MIRFunction, MIRLocal, MIRParam};
use typhon_mir::instr::{
    BasicBlockID,
    BinOpKind,
    LocalID,
    MIRConst,
    MIRInstr,
    Terminator,
    ValueID,
};
use typhon_mir::types::MIRType;
use typhon_source::types::Span;

/// Store two constants in locals and return their sum.
#[rstest::fixture]
pub fn sum_of_locals() -> MIRFunction {
    MIRFunction {
        name: "test_func".to_string(),
        params: vec![MIRParam { name: "x".to_string(), local: LocalID(0), ty: MIRType::Int }],
        return_type: MIRType::Int,
        locals: vec![
            MIRLocal { name: Some("x".to_string()), ty: MIRType::Int, mutable: false },
            MIRLocal { name: Some("y".to_string()), ty: MIRType::Int, mutable: false },
            MIRLocal { name: Some("z".to_string()), ty: MIRType::Int, mutable: false },
        ],
        blocks: vec![BasicBlock {
            id: BasicBlockID(0),
            instrs: vec![
                MIRInstr::Const(MIRConst::Int(10)),
                MIRInstr::Store { local: LocalID(1), value: ValueID(0) },
                MIRInstr::Const(MIRConst::Int(20)),
                MIRInstr::Store { local: LocalID(2), value: ValueID(1) },
                MIRInstr::Load { local: LocalID(1), ty: MIRType::Int },
                MIRInstr::Load { local: LocalID(2), ty: MIRType::Int },
                MIRInstr::BinOp {
                    op: BinOpKind::Add,
                    lhs: ValueID(2),
                    rhs: ValueID(3),
                    ty: MIRType::Int,
                },
            ],
            terminator: Terminator::Return(Some(ValueID(4))),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    }
}
