//! Integration tests for complete module compilation.
//!
//! These tests verify the end-to-end compilation pipeline from MIR to LLVM IR
//! and object files.

#[path = "fixtures/compilation.rs"]
pub mod mir;

use mir::{MirInputFixture, basic_block, mir_function, mir_input, mir_module};
use typhon_codegen_llvm::compilation;
use typhon_codegen_llvm::target::Target;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, BinOpKind, MirConst, MirInstr, MirOp, Terminator, ValueId};
use typhon_mir::module::MirModule;
use typhon_mir::types::MirType;

#[rstest::rstest]
fn module_plan_rechecks_native_proof(
    #[from(mir_module)] mut module: MirModule,
    #[from(mir_function)]
    #[with("answer", Some(i64::MAX))]
    function: MirFunction,
) {
    module.functions.push(function);

    let plan = compilation::ModulePlan::new(&module);
    let block = &mut module.functions[0].blocks[0];

    block.instrs.push(MirInstr::value(ValueId(1), MirOp::BinOp {
        lhs: ValueId(0),
        op: BinOpKind::Add,
        rhs: ValueId(0),
        ty: MirType::Int,
    }));
    block.terminator = Terminator::Return(Some(ValueId(1)));

    let error = plan.compile_ir(&module).unwrap_err();

    assert!(error.to_string().contains("overflow"), "{error}");
    assert!(compilation::compile_module(&module).unwrap().contains("define ptr @answer()"));
}

#[rstest::rstest]
fn module_plan_rejects_changed_functions(
    #[from(mir_module)] mut module: MirModule,
    #[from(mir_function)] function: MirFunction,
) {
    let plan = compilation::ModulePlan::new(&module);

    module.functions.push(function);

    let error = plan.compile_ir(&module).unwrap_err();

    assert!(error.to_string().contains("function list"), "{error}");
}

#[rstest::rstest]
fn module_plan_rejects_changed_signature(
    #[from(mir_module)] mut module: MirModule,
    #[from(mir_function)]
    #[with("answer", Some(42))]
    function: MirFunction,
) {
    module.functions.push(function);

    let plan = compilation::ModulePlan::new(&module);
    let function = &mut module.functions[0];

    function.return_type = MirType::None;
    function.blocks[0].instrs[0] = MirInstr::value(ValueId(0), MirOp::Const(MirConst::None));

    let error = plan.compile_ir(&module).unwrap_err();

    assert!(error.to_string().contains("signature"), "{error}");
}

/// Tests compiling an empty MIR module.
#[rstest::rstest]
fn test_empty_module_compilation(
    #[with("empty_module")]
    #[from(mir_module)]
    module: MirModule,
) {
    let result = compilation::compile_module(&module);

    assert!(result.is_ok(), "Empty module compilation should succeed");

    let llvm_ir = result.unwrap();

    assert!(llvm_ir.contains("empty_module"), "Module name should appear in IR");
}

/// Tests function ordering is preserved in IR.
#[rstest::rstest]
fn test_function_ordering_in_ir(
    #[with("ordering_test")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)]
    #[with("func_a")]
    func_a: MirFunction,
    #[from(mir_function)]
    #[with("func_b")]
    func_b: MirFunction,
) {
    module.functions = vec![func_a, func_b];

    let llvm_ir = compilation::compile_module(&module).unwrap();
    let first_position = llvm_ir.find("func_a").unwrap();
    let second_position = llvm_ir.find("func_b").unwrap();

    assert!(first_position < second_position, "Function ordering should be preserved");
}

/// Tests compiling a module with a function that returns a value.
#[rstest::rstest]
fn test_function_with_return_value(
    #[with("return_value_module")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)]
    #[with("constant_func", Some(42))]
    constant_function: MirFunction,
) {
    module.functions.push(constant_function);

    let result = compilation::compile_module(&module);

    assert!(result.is_ok(), "Function with return value should compile");

    let llvm_ir = result.unwrap();

    assert!(llvm_ir.contains("constant_func"), "Function name should appear in IR");
    assert!(llvm_ir.contains("ret"), "IR should contain return instruction");
    assert!(llvm_ir.contains("define i64 @constant_func()"), "{llvm_ir}");
    assert!(llvm_ir.contains("ret i64 42"), "{llvm_ir}");
    assert!(!llvm_ir.contains("@typhon_"), "{llvm_ir}");
}

/// Tests LLVM IR format contains expected elements.
#[rstest::rstest]
fn test_llvm_ir_format(
    #[with("format_test")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)] empty_function: MirFunction,
) {
    module.functions.push(empty_function);

    let llvm_ir = compilation::compile_module(&module).unwrap();

    assert!(llvm_ir.contains("source_filename"), "IR should have source filename");
    assert!(llvm_ir.contains("define"), "IR should have function definitions");
}

/// Tests LLVM IR contains correct function signatures.
#[rstest::rstest]
fn test_llvm_ir_signatures(
    #[with("signature_test")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)] empty_function: MirFunction,
    #[from(mir_function)]
    #[with("constant_func", Some(42))]
    constant_function: MirFunction,
) {
    module.functions = vec![empty_function, constant_function];

    let llvm_ir = compilation::compile_module(&module).unwrap();

    assert!(llvm_ir.contains("void"), "Void function should appear");
    assert!(llvm_ir.contains("ret"), "Return instructions should appear");
}

/// Tests module name appears correctly in LLVM IR.
#[rstest::rstest]
fn test_module_name_in_ir(
    #[with("custom_module_name")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)] empty_function: MirFunction,
) {
    module.functions.push(empty_function);

    let llvm_ir = compilation::compile_module(&module).unwrap();

    assert!(llvm_ir.contains("custom_module_name"), "Module name should appear in IR");
}

/// Tests that module verification succeeds for valid module.
#[rstest::rstest]
fn test_module_verification_success(
    #[with("valid_module")]
    #[from(mir_module)]
    module: MirModule,
) {
    let result = compilation::compile_module(&module);

    assert!(result.is_ok(), "Valid module should pass verification");
}

/// Tests module with control flow (branching).
#[rstest::rstest]
fn test_module_with_branching(
    mir_input: MirInputFixture,
    #[with("branch_module")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(basic_block)] mut entry: BasicBlock,
    #[from(basic_block)]
    #[with(1)]
    mut then_block: BasicBlock,
    #[from(basic_block)]
    #[with(2)]
    mut else_block: BasicBlock,
) {
    // Entry block with condition
    entry.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))));
    entry.instrs.push(MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(0))));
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

    // Then block
    then_block.instrs.push(MirInstr::value(ValueId(3), MirOp::Const(MirConst::Int(42))));
    then_block.terminator = Terminator::Return(Some(ValueId(3)));

    // Else block
    else_block.instrs.push(MirInstr::value(ValueId(4), MirOp::Const(MirConst::Int(0))));
    else_block.terminator = Terminator::Return(Some(ValueId(4)));

    let func = mir_input.function("branch_func", MirType::Int, vec![entry, then_block, else_block]);

    module.functions.push(func);

    let result = compilation::compile_module(&module);

    assert!(result.is_ok(), "Module with branching should compile");
}

/// Tests module with multiple functions calling each other.
#[rstest::rstest]
fn test_module_with_function_calls(
    #[with("test_module")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)]
    #[with("constant_func", Some(42))]
    constant_function: MirFunction,
    #[from(mir_function)] empty_function: MirFunction,
) {
    module.functions = vec![constant_function, empty_function];

    let result = compilation::compile_module(&module);

    assert!(result.is_ok(), "Module with multiple functions should compile");
}

/// Tests module with loop-like control flow.
#[rstest::rstest]
fn test_module_with_loop(
    mir_input: MirInputFixture,
    #[with("loop_module")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(basic_block)] mut entry: BasicBlock,
    #[from(basic_block)]
    #[with(1)]
    mut loop_header: BasicBlock,
    #[from(basic_block)]
    #[with(2)]
    mut exit: BasicBlock,
) {
    // Entry block branches to loop
    entry.terminator = Terminator::Branch(BasicBlockId(1));

    // Loop header with condition
    loop_header.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))));
    loop_header.instrs.push(MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(0))));
    loop_header.instrs.push(MirInstr::value(ValueId(2), MirOp::BinOp {
        op: BinOpKind::Gt,
        lhs: ValueId(0),
        rhs: ValueId(1),
        ty: MirType::Bool,
    }));
    loop_header.terminator = Terminator::CondBranch {
        condition: ValueId(2),
        then_block: BasicBlockId(1), // Loop back
        else_block: BasicBlockId(2), // Exit
    };

    // Exit block
    exit.terminator = Terminator::Return(None);

    let func = mir_input.function("loop_func", MirType::Void, vec![entry, loop_header, exit]);

    module.functions.push(func);

    let result = compilation::compile_module(&module);

    assert!(result.is_ok(), "Module with loop should compile");
}

/// Tests compiling a module with multiple functions.
#[rstest::rstest]
fn test_multiple_functions_module(
    #[with("multi_func_module")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)]
    #[with("test_func")]
    test_func: MirFunction,
    #[from(mir_function)]
    #[with("second_func")]
    second_func: MirFunction,
) {
    module.functions = vec![test_func, second_func];

    let result = compilation::compile_module(&module);

    assert!(result.is_ok(), "Module with multiple functions should compile");

    let llvm_ir = result.unwrap();

    assert!(llvm_ir.contains("test_func"), "First function should appear");
    assert!(llvm_ir.contains("second_func"), "Second function should appear");
}

/// Tests object file has valid binary format markers.
#[rstest::rstest]
fn test_object_file_format(
    #[with("opt_test")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)]
    #[with("constant_func", Some(42))]
    constant_function: MirFunction,
) {
    module.functions.push(constant_function);

    let target = Target::default();
    let obj_data = compilation::compile_to_object_file(&module, &target).unwrap();

    assert!(obj_data.len() > 4, "Object file should have valid header");
}

/// Tests object file generation produces non-empty output.
#[rstest::rstest]
fn test_object_file_generation(
    #[with("obj_test")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)] empty_function: MirFunction,
) {
    module.functions.push(empty_function);

    let target = Target::default();
    let result = compilation::compile_to_object_file(&module, &target);

    assert!(result.is_ok(), "Object file generation should succeed");

    let obj_data = result.unwrap();

    assert!(!obj_data.is_empty(), "Object file should not be empty");
}

/// Tests compiling a module with a single empty function.
#[rstest::rstest]
fn test_single_function_module(
    #[with("single_func_module")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)] empty_function: MirFunction,
) {
    module.functions.push(empty_function);

    let result = compilation::compile_module(&module);

    assert!(result.is_ok(), "Single function module should compile");

    let llvm_ir = result.unwrap();

    assert!(llvm_ir.contains("test_func"), "Function name should appear in IR");
    assert!(llvm_ir.contains("define"), "IR should contain function definition");
}
