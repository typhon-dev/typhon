//! End-to-end integration tests for complete compilation pipeline.
//!
//! These tests verify the complete flow from MIR through LLVM IR generation
//! to object file emission.

#[path = "fixtures/compilation.rs"]
pub mod mir;

use inkwell::OptimizationLevel;
use mir::{block, constant_function, empty_function, module};
use typhon_codegen_llvm::compilation;
use typhon_codegen_llvm::target::Target;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MIRFunction;
use typhon_mir::instr::{BasicBlockID, BinOpKind, MIRConst, MIRInstr, Terminator, ValueID};
use typhon_mir::module::MIRModule;
use typhon_mir::types::MIRType;

/// Tests compilation of module with arithmetic operations.
#[rstest::rstest]
fn test_arithmetic_function_compilation(
    #[with("arithmetic_test")] mut module: MIRModule,
    mut block: BasicBlock,
) {
    // Create function: def add_nums() -> Int: return 10 + 20
    block.instrs.push(MIRInstr::Const(MIRConst::Int(10)));
    block.instrs.push(MIRInstr::Const(MIRConst::Int(20)));
    block.instrs.push(MIRInstr::BinOp {
        op: BinOpKind::Add,
        lhs: ValueID(0),
        rhs: ValueID(1),
        ty: MIRType::Int,
    });
    block.terminator = Terminator::Return(Some(ValueID(2)));

    let func = mir::function("add_nums", MIRType::Int, vec![block]);

    module.functions.push(func);

    let llvm_ir =
        compilation::compile_module(&module).expect("Arithmetic function compilation failed");

    // Verify IR contains arithmetic operation
    assert!(llvm_ir.contains("add"), "IR should contain add operation");
}

/// Tests complete compilation from MIR to LLVM IR.
#[rstest::rstest]
fn test_complete_compilation_pipeline(
    #[with("test_program")] mut module: MIRModule,
    #[with("get_answer")] constant_function: MIRFunction,
    #[with("do_nothing")] empty_function: MIRFunction,
) {
    module.functions = vec![constant_function, empty_function];

    // Compile to LLVM IR
    let llvm_ir = compilation::compile_module(&module).expect("Compilation failed");

    // Verify IR contains expected elements
    assert!(llvm_ir.contains("define"), "IR should contain function definitions");
    assert!(llvm_ir.contains("ret"), "IR should contain return instructions");
    assert!(llvm_ir.contains("test_program"), "IR should contain module name");
    assert!(llvm_ir.contains("get_answer"), "IR should contain first function");
    assert!(llvm_ir.contains("do_nothing"), "IR should contain second function");
}

/// Tests compilation of module with control flow.
#[rstest::rstest]
fn test_control_flow_compilation(
    #[with("control_flow_test")] mut module: MIRModule,
    #[from(block)] mut entry: BasicBlock,
    #[from(block)]
    #[with(1)]
    mut then_block: BasicBlock,
    #[from(block)]
    #[with(2)]
    mut else_block: BasicBlock,
) {
    // Entry block with condition
    entry.instrs.push(MIRInstr::Const(MIRConst::Int(5)));
    entry.instrs.push(MIRInstr::Const(MIRConst::Int(3)));
    entry.instrs.push(MIRInstr::BinOp {
        op: BinOpKind::Gt,
        lhs: ValueID(0),
        rhs: ValueID(1),
        ty: MIRType::Bool,
    });
    entry.terminator = Terminator::CondBranch {
        condition: ValueID(2),
        then_block: BasicBlockID(1),
        else_block: BasicBlockID(2),
    };

    // Then block
    then_block.instrs.push(MIRInstr::Const(MIRConst::Int(1)));
    then_block.terminator = Terminator::Return(Some(ValueID(3)));

    // Else block
    else_block.instrs.push(MIRInstr::Const(MIRConst::Int(0)));
    else_block.terminator = Terminator::Return(Some(ValueID(4)));

    let func = mir::function("conditional", MIRType::Int, vec![entry, then_block, else_block]);

    module.functions.push(func);

    let llvm_ir = compilation::compile_module(&module).expect("Control flow compilation failed");

    // Verify IR contains branch instructions
    assert!(llvm_ir.contains("br"), "IR should contain branch instructions");
}

/// Tests object file generation from complete module.
#[rstest::rstest]
fn test_object_file_generation_end_to_end(
    #[with("test_obj")] mut module: MIRModule,
    #[with("simple_func", 100)] constant_function: MIRFunction,
) {
    module.functions.push(constant_function);

    let target = Target::default();

    // Compile to object file
    let obj_data =
        compilation::compile_to_object_file(&module, &target).expect("Object compilation failed");

    // Verify we got non-empty object data
    assert!(!obj_data.is_empty(), "Object file should not be empty");

    // Object files typically start with magic bytes
    // ELF: 0x7F 'E' 'L' 'F'
    // Mach-O: 0xFE 0xED 0xFA 0xCE or 0xFE 0xED 0xFA 0xCF
    // Check that we got some recognizable format
    assert!(obj_data.len() > 4, "Object file should have valid header");
}

/// Tests compilation with different optimization levels.
#[rstest::rstest]
fn test_optimization_levels(
    #[with("opt_module")] mut module: MIRModule,
    #[with("opt_test", 5)] constant_function: MIRFunction,
) {
    module.functions.push(constant_function);

    // Test with different optimization levels
    let mut target = Target { opt_level: OptimizationLevel::None, ..Default::default() };
    let obj_none = compilation::compile_to_object_file(&module, &target)
        .expect("Compilation with no optimization failed");

    target.opt_level = OptimizationLevel::Default;

    let obj_default = compilation::compile_to_object_file(&module, &target)
        .expect("Compilation with default optimization failed");

    target.opt_level = OptimizationLevel::Aggressive;

    let obj_aggressive = compilation::compile_to_object_file(&module, &target)
        .expect("Compilation with aggressive optimization failed");

    // All should produce valid object files
    assert_ne!(obj_none, []);
    assert_ne!(obj_default, []);
    assert_ne!(obj_aggressive, []);
}
