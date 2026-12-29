//! Single-block integer arithmetic for optimizer and validation tests.
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MirFunction, MirLocal, MirParam};
use typhon_mir::instr::{
    BasicBlockId,
    BinOpKind,
    LocalId,
    MirConst,
    MirInstr,
    Terminator,
    ValueId,
};
use typhon_mir::types::MirType;
use typhon_source::types::Span;

/// Store two constants in locals and return their sum.
#[rstest::fixture]
pub fn sum_of_locals() -> MirFunction {
    MirFunction {
        name: "test_func".to_string(),
        params: vec![MirParam { name: "x".to_string(), local: LocalId(0), ty: MirType::Int }],
        return_type: MirType::Int,
        locals: vec![
            MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: false },
            MirLocal { name: Some("y".to_string()), ty: MirType::Int, mutable: false },
            MirLocal { name: Some("z".to_string()), ty: MirType::Int, mutable: false },
        ],
        blocks: vec![BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![
                MirInstr::Const(MirConst::Int(10)),
                MirInstr::Store { local: LocalId(1), value: ValueId(0) },
                MirInstr::Const(MirConst::Int(20)),
                MirInstr::Store { local: LocalId(2), value: ValueId(1) },
                MirInstr::Load { local: LocalId(1), ty: MirType::Int },
                MirInstr::Load { local: LocalId(2), ty: MirType::Int },
                MirInstr::BinOp {
                    op: BinOpKind::Add,
                    lhs: ValueId(2),
                    rhs: ValueId(3),
                    ty: MirType::Int,
                },
            ],
            terminator: Terminator::Return(Some(ValueId(4))),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    }
}
