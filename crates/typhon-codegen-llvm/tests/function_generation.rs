//! Function generation tests for LLVM codegen.
//!
//! Tests complete function generation including signature translation,
//! parameter setup, local allocation, and function verification.
//! Handwritten MIR fixtures use explicit result IDs, with gaps around some effects.

#[path = "fixtures/compilation.rs"]
pub mod compilation;

#[path = "fixtures/context.rs"]
pub mod fixtures;

use std::f64;

use compilation::{MirInputFixture, mir_input};
use fixtures::{TestContext, context};
use inkwell::context::Context;
use typhon_codegen_llvm::functions;
use typhon_mir::function::MirLocal;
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

#[rstest::rstest]
fn test_complete_arithmetic_function(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def complex_calc(a: Int, b: Int, c: Int) -> Int:
    //           x = a + b
    //           y = x * c
    //           z = y - a
    //           return z
    let mut ctx = context.for_functions();
    let locals = vec![
        MirLocal { name: Some("a".to_string()), ty: MirType::Int, mutable: false },
        MirLocal { name: Some("b".to_string()), ty: MirType::Int, mutable: false },
        MirLocal { name: Some("c".to_string()), ty: MirType::Int, mutable: false },
        MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: true },
        MirLocal { name: Some("y".to_string()), ty: MirType::Int, mutable: true },
        MirLocal { name: Some("z".to_string()), ty: MirType::Int, mutable: true },
    ];
    let mut block = mir_input.create_block(BasicBlockId(0));

    // x = a + b
    block
        .instrs
        .push(MirInstr::value(ValueId(0), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    block
        .instrs
        .push(MirInstr::value(ValueId(1), MirOp::Load { local: LocalId(1), ty: MirType::Int }));
    block.instrs.push(MirInstr::value(ValueId(2), MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: ValueId(0),
        rhs: ValueId(1),
        ty: MirType::Int,
    }));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(3), value: ValueId(2) }));
    // y = x * c
    block
        .instrs
        .push(MirInstr::value(ValueId(4), MirOp::Load { local: LocalId(3), ty: MirType::Int }));
    block
        .instrs
        .push(MirInstr::value(ValueId(5), MirOp::Load { local: LocalId(2), ty: MirType::Int }));
    block.instrs.push(MirInstr::value(ValueId(6), MirOp::BinOp {
        op: BinOpKind::Mul,
        lhs: ValueId(4),
        rhs: ValueId(5),
        ty: MirType::Int,
    }));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(4), value: ValueId(6) }));
    // z = y - a
    block
        .instrs
        .push(MirInstr::value(ValueId(8), MirOp::Load { local: LocalId(4), ty: MirType::Int }));
    block
        .instrs
        .push(MirInstr::value(ValueId(9), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    block.instrs.push(MirInstr::value(ValueId(10), MirOp::BinOp {
        op: BinOpKind::Sub,
        lhs: ValueId(8),
        rhs: ValueId(9),
        ty: MirType::Int,
    }));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(5), value: ValueId(10) }));
    // return z
    block
        .instrs
        .push(MirInstr::value(ValueId(12), MirOp::Load { local: LocalId(5), ty: MirType::Int }));
    block.terminator = Terminator::Return(Some(ValueId(12)));

    let mir_func = mir_input.create_test_function(
        "complex_calc",
        vec![("a", MirType::Int), ("b", MirType::Int), ("c", MirType::Int)],
        MirType::Int,
        locals,
        vec![block],
    );
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert_eq!(llvm_func.count_params(), 3);
    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_complete_function_with_comparison(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def max(a: Int, b: Int) -> Int:
    //           if a > b:
    //               return a
    //           return b
    let mut ctx = context.for_functions();
    let locals = vec![
        MirLocal { name: Some("a".to_string()), ty: MirType::Int, mutable: false },
        MirLocal { name: Some("b".to_string()), ty: MirType::Int, mutable: false },
    ];

    // Entry: compare a > b
    let mut entry = mir_input.create_block(BasicBlockId(0));

    entry
        .instrs
        .push(MirInstr::value(ValueId(0), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    entry
        .instrs
        .push(MirInstr::value(ValueId(1), MirOp::Load { local: LocalId(1), ty: MirType::Int }));
    entry.instrs.push(MirInstr::value(ValueId(2), MirOp::BinOp {
        op: BinOpKind::Gt,
        lhs: ValueId(0),
        rhs: ValueId(1),
        ty: MirType::Bool,
    }));
    entry.terminator = Terminator::CondBranch {
        condition: ValueId(2),
        then_block: BasicBlockId(1),
        else_block: BasicBlockId(2),
    };

    // Then: return a
    let mut then_block = mir_input.create_block(BasicBlockId(1));

    then_block
        .instrs
        .push(MirInstr::value(ValueId(3), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    then_block.terminator = Terminator::Return(Some(ValueId(3)));

    // Else: return b
    let mut else_block = mir_input.create_block(BasicBlockId(2));

    else_block
        .instrs
        .push(MirInstr::value(ValueId(4), MirOp::Load { local: LocalId(1), ty: MirType::Int }));
    else_block.terminator = Terminator::Return(Some(ValueId(4)));

    let mir_func = mir_input.create_test_function(
        "max",
        vec![("a", MirType::Int), ("b", MirType::Int)],
        MirType::Int,
        locals,
        vec![entry, then_block, else_block],
    );
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_complete_function_with_loop_simulation(
    mir_input: MirInputFixture,
    #[by_ref] context: &Context,
) {
    // Test function that simulates a simple loop with branching
    // def count() -> Int:
    //     i = 0
    //     goto loop
    // loop:
    //     i = i + 1
    //     if i < 10:
    //         goto loop
    //     return i
    let mut ctx = context.for_functions();
    let locals = vec![MirLocal { name: Some("i".to_string()), ty: MirType::Int, mutable: true }];

    // Entry: i = 0, goto loop
    let mut entry = mir_input.create_block(BasicBlockId(0));

    entry.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(0))));
    entry.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }));
    entry.terminator = Terminator::Branch(BasicBlockId(1));

    // Loop: i = i + 1, check condition
    let mut loop_block = mir_input.create_block(BasicBlockId(1));

    loop_block
        .instrs
        .push(MirInstr::value(ValueId(2), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    loop_block.instrs.push(MirInstr::value(ValueId(3), MirOp::Const(MirConst::Int(1))));
    loop_block.instrs.push(MirInstr::value(ValueId(4), MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: ValueId(2),
        rhs: ValueId(3),
        ty: MirType::Int,
    }));
    loop_block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(4) }));
    loop_block
        .instrs
        .push(MirInstr::value(ValueId(6), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    loop_block.instrs.push(MirInstr::value(ValueId(7), MirOp::Const(MirConst::Int(10))));
    loop_block.instrs.push(MirInstr::value(ValueId(8), MirOp::BinOp {
        op: BinOpKind::Lt,
        lhs: ValueId(6),
        rhs: ValueId(7),
        ty: MirType::Bool,
    }));
    loop_block.terminator = Terminator::CondBranch {
        condition: ValueId(8),
        then_block: BasicBlockId(1), // loop back
        else_block: BasicBlockId(2), // exit
    };

    // Exit: return i
    let mut exit = mir_input.create_block(BasicBlockId(2));

    exit.instrs
        .push(MirInstr::value(ValueId(9), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    exit.terminator = Terminator::Return(Some(ValueId(9)));

    let mir_func = mir_input
        .create_test_function("count", vec![], MirType::Int, locals, vec![entry, loop_block, exit]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_call_no_args(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def caller() -> Int:
    //           f = get_function()
    //           return call(f, [])
    let mut ctx = context.for_functions();
    let locals = vec![MirLocal {
        name: Some("f".to_string()),
        ty: MirType::Function { params: vec![], return_type: Box::new(MirType::Int) },
        mutable: false,
    }];
    let mut block = mir_input.create_block(BasicBlockId(0));

    // Get function object (simulated with a constant for testing)
    block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::None))); // Placeholder for function
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }));
    // Load function
    block.instrs.push(MirInstr::value(ValueId(2), MirOp::Load {
        local: LocalId(0),
        ty: MirType::Function { params: vec![], return_type: Box::new(MirType::Int) },
    }));
    // Call with no args
    block.instrs.push(MirInstr::value(ValueId(3), MirOp::Call {
        callee: ValueId(2),
        args: vec![],
        ty: MirType::Int,
    }));
    block.terminator = Terminator::Return(Some(ValueId(3)));

    let mir_func =
        mir_input.create_test_function("caller", vec![], MirType::Int, locals, vec![block]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_call_with_args(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def caller() -> Int:
    //           f = get_function()
    //           x = 10
    //           y = 20
    //           return call(f, [x, y])
    let mut ctx = context.for_functions();
    let locals = vec![
        MirLocal {
            name: Some("f".to_string()),
            ty: MirType::Function {
                params: vec![MirType::Int, MirType::Int],
                return_type: Box::new(MirType::Int),
            },
            mutable: false,
        },
        MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: false },
        MirLocal { name: Some("y".to_string()), ty: MirType::Int, mutable: false },
    ];
    let mut block = mir_input.create_block(BasicBlockId(0));

    // Get function
    block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::None)));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }));
    // x = 10
    block.instrs.push(MirInstr::value(ValueId(2), MirOp::Const(MirConst::Int(10))));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(1), value: ValueId(2) }));
    // y = 20
    block.instrs.push(MirInstr::value(ValueId(4), MirOp::Const(MirConst::Int(20))));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(2), value: ValueId(4) }));
    // Load all
    block.instrs.push(MirInstr::value(ValueId(6), MirOp::Load {
        local: LocalId(0),
        ty: MirType::Function {
            params: vec![MirType::Int, MirType::Int],
            return_type: Box::new(MirType::Int),
        },
    }));
    block
        .instrs
        .push(MirInstr::value(ValueId(7), MirOp::Load { local: LocalId(1), ty: MirType::Int }));
    block
        .instrs
        .push(MirInstr::value(ValueId(8), MirOp::Load { local: LocalId(2), ty: MirType::Int }));
    // Call with args
    block.instrs.push(MirInstr::value(ValueId(9), MirOp::Call {
        callee: ValueId(6),
        args: vec![ValueId(7), ValueId(8)],
        ty: MirType::Int,
    }));
    block.terminator = Terminator::Return(Some(ValueId(9)));

    let mir_func =
        mir_input.create_test_function("caller", vec![], MirType::Int, locals, vec![block]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_verification_passes(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test that a well-formed function passes LLVM verification
    let mut ctx = context.for_functions();
    let mut block = mir_input.create_block(BasicBlockId(0));

    block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(100))));
    block.terminator = Terminator::Return(Some(ValueId(0)));

    let mir_func =
        mir_input.create_test_function("test_verify", vec![], MirType::Int, vec![], vec![block]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    // Explicit verification test
    assert!(llvm_func.verify(true), "Function should pass LLVM verification");

    // Also verify the module
    assert!(ctx.module.verify().is_ok(), "Module should also pass verification");
}

#[rstest::rstest]
fn test_function_with_conditional_branch(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def abs(x: Int) -> Int:
    //           if x < 0:
    //               return -x
    //           return x
    let mut ctx = context.for_functions();
    let locals = vec![MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: false }];

    // Entry block
    let mut entry = mir_input.create_block(BasicBlockId(0));

    entry
        .instrs
        .push(MirInstr::value(ValueId(0), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    entry.instrs.push(MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(0))));
    entry.instrs.push(MirInstr::value(ValueId(2), MirOp::BinOp {
        op: BinOpKind::Lt,
        lhs: ValueId(0),
        rhs: ValueId(1),
        ty: MirType::Bool,
    }));
    entry.terminator = Terminator::CondBranch {
        condition: ValueId(2),
        then_block: BasicBlockId(1),
        else_block: BasicBlockId(2),
    };

    // Then block (return -x)
    let mut then_block = mir_input.create_block(BasicBlockId(1));

    then_block
        .instrs
        .push(MirInstr::value(ValueId(3), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    then_block.instrs.push(MirInstr::value(ValueId(4), MirOp::Const(MirConst::Int(0))));
    then_block.instrs.push(MirInstr::value(ValueId(5), MirOp::BinOp {
        op: BinOpKind::Sub,
        lhs: ValueId(4),
        rhs: ValueId(3),
        ty: MirType::Int,
    }));
    then_block.terminator = Terminator::Return(Some(ValueId(5)));

    // Else block (return x)
    let mut else_block = mir_input.create_block(BasicBlockId(2));

    else_block
        .instrs
        .push(MirInstr::value(ValueId(6), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    else_block.terminator = Terminator::Return(Some(ValueId(6)));

    let mir_func = mir_input.create_test_function(
        "abs",
        vec![("x", MirType::Int)],
        MirType::Int,
        locals,
        vec![entry, then_block, else_block],
    );
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert_eq!(llvm_func.count_basic_blocks(), 3); // 3 blocks: entry, then_block, else_block

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_with_float_return(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def get_pi() -> Float: return 3.14159
    let mut ctx = context.for_functions();
    let mut block = mir_input.create_block(BasicBlockId(0));

    block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Float(f64::consts::PI))));
    block.terminator = Terminator::Return(Some(ValueId(0)));

    let mir_func =
        mir_input.create_test_function("get_pi", vec![], MirType::Float, vec![], vec![block]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_with_local_variable(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def compute() -> Int:
    //           x = 10
    //           return x
    let mut ctx = context.for_functions();
    let locals = vec![MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: true }];
    let mut block = mir_input.create_block(BasicBlockId(0));

    block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(10))));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }));
    block
        .instrs
        .push(MirInstr::value(ValueId(2), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    block.terminator = Terminator::Return(Some(ValueId(2)));

    let mir_func =
        mir_input.create_test_function("compute", vec![], MirType::Int, locals, vec![block]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_with_multiple_locals(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def calculate() -> Int:
    //           x = 5
    //           y = 10
    //           return x + y
    let mut ctx = context.for_functions();
    let locals =
        vec![MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: true }, MirLocal {
            name: Some("y".to_string()),
            ty: MirType::Int,
            mutable: true,
        }];
    let mut block = mir_input.create_block(BasicBlockId(0));

    // x = 5
    block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(5))));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }));
    // y = 10
    block.instrs.push(MirInstr::value(ValueId(2), MirOp::Const(MirConst::Int(10))));
    block.instrs.push(MirInstr::effect(MirOp::Store { local: LocalId(1), value: ValueId(2) }));
    // load x and y
    block
        .instrs
        .push(MirInstr::value(ValueId(4), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    block
        .instrs
        .push(MirInstr::value(ValueId(5), MirOp::Load { local: LocalId(1), ty: MirType::Int }));
    // x + y
    block.instrs.push(MirInstr::value(ValueId(6), MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: ValueId(4),
        rhs: ValueId(5),
        ty: MirType::Int,
    }));
    block.terminator = Terminator::Return(Some(ValueId(6)));

    let mir_func =
        mir_input.create_test_function("calculate", vec![], MirType::Int, locals, vec![block]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_with_multiple_parameters(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def add(a: Int, b: Int) -> Int: return a + b
    let mut ctx = context.for_functions();
    let locals = vec![
        MirLocal { name: Some("a".to_string()), ty: MirType::Int, mutable: false },
        MirLocal { name: Some("b".to_string()), ty: MirType::Int, mutable: false },
    ];
    let mut block = mir_input.create_block(BasicBlockId(0));

    block
        .instrs
        .push(MirInstr::value(ValueId(0), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    block
        .instrs
        .push(MirInstr::value(ValueId(1), MirOp::Load { local: LocalId(1), ty: MirType::Int }));
    block.instrs.push(MirInstr::value(ValueId(2), MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: ValueId(0),
        rhs: ValueId(1),
        ty: MirType::Int,
    }));
    block.terminator = Terminator::Return(Some(ValueId(2)));

    let mir_func = mir_input.create_test_function(
        "add",
        vec![("a", MirType::Int), ("b", MirType::Int)],
        MirType::Int,
        locals,
        vec![block],
    );
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert_eq!(llvm_func.count_params(), 2);
    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_with_single_parameter(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def identity(x: Int) -> Int: return x
    let mut ctx = context.for_functions();
    let locals = vec![MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: false }];
    let mut block = mir_input.create_block(BasicBlockId(0));

    block
        .instrs
        .push(MirInstr::value(ValueId(0), MirOp::Load { local: LocalId(0), ty: MirType::Int }));
    block.terminator = Terminator::Return(Some(ValueId(0)));

    let mir_func = mir_input.create_test_function(
        "identity",
        vec![("x", MirType::Int)],
        MirType::Int,
        locals,
        vec![block],
    );
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert_eq!(llvm_func.count_params(), 1);
    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_with_unconditional_branch(
    mir_input: MirInputFixture,
    #[by_ref] context: &Context,
) {
    // Test: def simple_branch() -> Int:
    //           goto next
    //       next:
    //           return 42
    let mut ctx = context.for_functions();
    let mut entry = mir_input.create_block(BasicBlockId(0));

    entry.terminator = Terminator::Branch(BasicBlockId(1));

    let mut next = mir_input.create_block(BasicBlockId(1));

    next.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(42))));
    next.terminator = Terminator::Return(Some(ValueId(0)));

    let mir_func =
        mir_input
            .create_test_function("simple_branch", vec![], MirType::Int, vec![], vec![entry, next]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_function_with_void_return(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def do_nothing() -> Void: return
    let mut ctx = context.for_functions();
    let mut block = mir_input.create_block(BasicBlockId(0));

    block.terminator = Terminator::Return(None);

    let mir_func =
        mir_input.create_test_function("do_nothing", vec![], MirType::Void, vec![], vec![block]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert!(llvm_func.get_type().get_return_type().is_none(), "Expected void return type");
    assert!(llvm_func.verify(true), "Function verification failed");
}

#[rstest::rstest]
fn test_simple_function_no_params(mir_input: MirInputFixture, #[by_ref] context: &Context) {
    // Test: def get_answer() -> Int: return 42
    let mut ctx = context.for_functions();
    let mut block = mir_input.create_block(BasicBlockId(0));

    block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(42))));
    block.terminator = Terminator::Return(Some(ValueId(0)));

    let mir_func =
        mir_input.create_test_function("get_answer", vec![], MirType::Int, vec![], vec![block]);
    let llvm_func =
        functions::generate_function(&mut ctx, &mir_func).expect("Function generation failed");

    assert_eq!(llvm_func.get_name().to_str().unwrap(), "get_answer");
    assert_eq!(llvm_func.count_params(), 0);
    assert!(llvm_func.verify(true), "Function verification failed");
}
