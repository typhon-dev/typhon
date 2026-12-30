//! Basic IR construction tests
//!
//! Tests for constructing simple MIR programs using the builder API.

use rustc_hash::FxHashMap;
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::instr::{BasicBlockId, BinOpKind, LocalId, MirConst, MirOp, Terminator, UnOpKind};
use typhon_mir::module::MirModule;
use typhon_mir::types::MirType;

#[test]
fn block_selection_survives_growth_and_out_of_order_writes() {
    let mut builder = FunctionBuilder::new("branches".to_owned(), vec![], MirType::Int);

    assert!(!builder.is_current_block_terminated());

    let entry = builder.create_block();

    builder.switch_to_block(entry);

    for _ in 0..128 {
        builder.create_block();
    }

    let exit = builder.create_block();

    assert!(!builder.is_current_block_terminated());

    builder.switch_to_block(exit);

    let value = builder.emit_value(MirOp::Const(MirConst::Int(42)));

    builder.set_terminator(Terminator::Return(Some(value)));

    assert!(builder.is_current_block_terminated());

    builder.switch_to_block(entry);

    assert!(!builder.is_current_block_terminated());

    builder.set_terminator(Terminator::Branch(exit));

    assert!(builder.is_current_block_terminated());

    builder.switch_to_block(BasicBlockId(u32::MAX));

    assert!(!builder.is_current_block_terminated());

    let function = builder.build();
    let first = function.blocks.first().unwrap();
    let last = function.blocks.last().unwrap();

    assert_eq!(first.id, entry);
    assert!(first.instrs.is_empty());
    assert!(matches!(first.terminator, Terminator::Branch(id) if id == exit));
    assert_eq!(last.id, exit);
    assert_eq!(last.instrs.len(), 1);
    assert_eq!(last.instrs[0].result(), Some(value));
    assert!(matches!(last.instrs[0].op(), MirOp::Const(MirConst::Int(42))));
    assert!(matches!(last.terminator, Terminator::Return(Some(id)) if id == value));
}

#[test]
fn results_survive_gaps_effects_and_removal() {
    let mut builder = FunctionBuilder::new("sparse".to_owned(), vec![], MirType::Int);
    let entry = builder.create_block();
    let exit = builder.create_block();

    builder.switch_to_block(entry);
    builder.emit_value(MirOp::Const(MirConst::Int(100)));
    builder.allocate_value();

    let lhs = builder.emit_value(MirOp::Const(MirConst::Int(40)));

    builder.emit_effect(MirOp::IncRef(lhs));
    builder.set_terminator(Terminator::Branch(exit));
    builder.switch_to_block(exit);

    let rhs = builder.emit_value(MirOp::Const(MirConst::Int(2)));
    let sum = builder.emit_value(MirOp::BinOp { lhs, op: BinOpKind::Add, rhs, ty: MirType::Int });

    builder.set_terminator(Terminator::Return(Some(sum)));

    let mut function = builder.build();

    function.blocks[0].instrs.remove(0);

    assert_eq!(rhs.0, 3);
    assert_eq!(
        function.to_string(),
        concat!(
            "func @sparse() -> Int {\n",
            "  bb0:\n",
            "    %2 = const 40 : Int\n",
            "    incref %2\n",
            "    br bb1\n",
            "  bb1:\n",
            "    %3 = const 2 : Int\n",
            "    %4 = binop Add, %2, %3 : Int\n",
            "    ret %4\n",
            "}\n",
        )
    );
}

#[test]
fn test_constant_expression() {
    // Build: def get_answer() -> Int: return 42
    let mut builder = FunctionBuilder::new("get_answer".to_string(), vec![], MirType::Int);
    let entry = builder.create_block();

    builder.switch_to_block(entry);

    let const_val = builder.emit_value(MirOp::Const(MirConst::Int(42)));

    builder.set_terminator(Terminator::Return(Some(const_val)));

    let function = builder.build();

    assert_eq!(function.name, "get_answer");
    assert_eq!(function.params.len(), 0);
    assert_eq!(function.blocks[0].instrs.len(), 1);
}

#[test]
fn test_control_flow() {
    // Build: def abs(x: Int) -> Int:
    //     if x < 0:
    //         return -x
    //     return x
    let mut builder = FunctionBuilder::new(
        "abs".to_string(),
        vec![("x".to_string(), MirType::Int)],
        MirType::Int,
    );
    let entry = builder.create_block();
    let then_block = builder.create_block();
    let else_block = builder.create_block();

    // Entry block: load x and compare
    builder.switch_to_block(entry);

    let x_val = builder.emit_value(MirOp::Load { local: LocalId(0), ty: MirType::Int });
    let zero = builder.emit_value(MirOp::Const(MirConst::Int(0)));
    let cond = builder.emit_value(MirOp::BinOp {
        op: BinOpKind::Lt,
        lhs: x_val,
        rhs: zero,
        ty: MirType::Bool,
    });

    builder.set_terminator(Terminator::CondBranch { condition: cond, then_block, else_block });

    // Then block: return -x
    builder.switch_to_block(then_block);

    let x_val2 = builder.emit_value(MirOp::Load { local: LocalId(0), ty: MirType::Int });
    let neg_x =
        builder.emit_value(MirOp::UnOp { op: UnOpKind::Neg, operand: x_val2, ty: MirType::Int });

    builder.set_terminator(Terminator::Return(Some(neg_x)));

    // Else block: return x
    builder.switch_to_block(else_block);

    let x_val3 = builder.emit_value(MirOp::Load { local: LocalId(0), ty: MirType::Int });

    builder.set_terminator(Terminator::Return(Some(x_val3)));

    let function = builder.build();

    assert_eq!(function.blocks.len(), 3);
    assert_eq!(function.name, "abs");
}

#[test]
fn test_module_creation() {
    let module = MirModule {
        name: "test_module".to_string(),
        functions: vec![],
        globals: vec![],
        types: vec![],
        value_names: FxHashMap::default(),
    };

    assert_eq!(module.name, "test_module");
    assert!(module.functions.is_empty());
}

#[test]
fn test_pretty_print() {
    // Build simple function and test pretty printing
    let mut builder = FunctionBuilder::new(
        "add".to_string(),
        vec![("a".to_string(), MirType::Int), ("b".to_string(), MirType::Int)],
        MirType::Int,
    );
    let entry = builder.create_block();

    builder.switch_to_block(entry);

    let a_val = builder.emit_value(MirOp::Load { local: LocalId(0), ty: MirType::Int });
    let b_val = builder.emit_value(MirOp::Load { local: LocalId(1), ty: MirType::Int });
    let result = builder.emit_value(MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: a_val,
        rhs: b_val,
        ty: MirType::Int,
    });

    builder.set_terminator(Terminator::Return(Some(result)));

    let function = builder.build();
    let output = format!("{function}");

    // Verify output contains expected elements
    assert!(output.contains("func @add"));
    assert!(output.contains("%a: Int"));
    assert!(output.contains("%b: Int"));
    assert!(output.contains("-> Int"));
    assert!(output.contains("bb0:"));
    assert!(output.contains("load"));
    assert!(output.contains("binop"));
    assert!(output.contains("ret"));
}

#[test]
fn test_simple_arithmetic() {
    // Build: def add(a: Int, b: Int) -> Int: return a + b
    let mut builder = FunctionBuilder::new(
        "add".to_string(),
        vec![("a".to_string(), MirType::Int), ("b".to_string(), MirType::Int)],
        MirType::Int,
    );
    let entry = builder.create_block();

    builder.switch_to_block(entry);

    // Load parameters
    let a_val = builder.emit_value(MirOp::Load { local: LocalId(0), ty: MirType::Int });
    let b_val = builder.emit_value(MirOp::Load { local: LocalId(1), ty: MirType::Int });

    // Add them
    let result = builder.emit_value(MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: a_val,
        rhs: b_val,
        ty: MirType::Int,
    });

    // Return result
    builder.set_terminator(Terminator::Return(Some(result)));

    let function = builder.build();

    // Verify structure
    assert_eq!(function.name, "add");
    assert_eq!(function.params.len(), 2);
    assert_eq!(function.return_type, MirType::Int);
    assert_eq!(function.blocks.len(), 1);
    assert_eq!(function.blocks[0].instrs.len(), 3);
}
