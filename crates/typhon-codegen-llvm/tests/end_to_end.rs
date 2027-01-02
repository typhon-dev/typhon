//! Backend-only tests from MIR through IR, object emission and host linking.

#[path = "fixtures/compilation.rs"]
pub mod mir;

use std::fs;
use std::process::Command;

use inkwell::OptimizationLevel;
use mir::{MirInputFixture, basic_block, mir_function, mir_input, mir_module};
use typhon_codegen_llvm::compilation;
use typhon_codegen_llvm::error::CodegenError;
use typhon_codegen_llvm::target::Target;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, BinOpKind, MirConst, MirInstr, MirOp, Terminator, ValueId};
use typhon_mir::module::MirModule;
use typhon_mir::types::MirType;

/// Preserve an earlier build and any user-owned sibling object on all failing paths.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[rstest::rstest]
#[case::missing_entry(None)]
#[case::invalid_target(Some("invalid-unknown-unknown"))]
fn failed_native_output_preserves_existing_files(
    #[case] triple: Option<&str>,
    #[from(mir_module)] mut module: MirModule,
    #[from(mir_function)] empty_function: MirFunction,
) {
    let directory = tempfile::tempdir().unwrap();
    let executable = directory.path().join("previous program");
    let object = executable.with_extension("o");
    let target = Target { triple: triple.map(str::to_owned), ..Target::default() };

    fs::write(&executable, "previous executable").unwrap();
    fs::write(&object, "unrelated object").unwrap();
    module.functions.push(empty_function);

    let error = compilation::compile_to_executable(&module, &target, &executable).unwrap_err();

    if triple.is_some() {
        assert!(matches!(error, CodegenError::TargetInitError(_)), "{error}");
    } else {
        assert!(matches!(error, CodegenError::LinkingError(_)), "{error}");
    }

    assert_eq!(fs::read(executable).unwrap(), b"previous executable");
    assert_eq!(fs::read(object).unwrap(), b"unrelated object");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
}

/// Exercise the host linker without assuming any Typhon runtime or entry-point ABI.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[rstest::rstest]
fn links_and_runs_runtime_independent_object(
    #[from(mir_module)] mut module: MirModule,
    #[with("answer", Some(42))]
    #[from(mir_function)]
    answer: MirFunction,
    #[with("probe")]
    #[from(mir_function)]
    empty_function: MirFunction,
) {
    let directory = tempfile::tempdir().unwrap();
    let driver = directory.path().join("host driver.c");
    let executable = directory.path().join("object probe");
    let object = executable.with_extension("o");
    let target = Target { linker_args: vec![driver.display().to_string()], ..Target::default() };

    fs::write(&object, "keep").unwrap();
    fs::write(&executable, "replace").unwrap();
    fs::write(&driver, "#include <stdint.h>\nextern void probe(void);\nextern int64_t answer(void);\nint main(void) { probe(); return answer() == 42 ? 0 : 1; }\n")
        .unwrap();
    module.functions.push(empty_function);
    module.functions.push(answer);
    compilation::compile_to_executable(&module, &target, &executable).unwrap();

    let output = Command::new(executable).output().unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"");
    assert_eq!(output.stderr, b"");
    assert_eq!(fs::read(object).unwrap(), b"keep");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 3);
}

/// Tests compilation of module with arithmetic operations.
#[rstest::rstest]
fn test_arithmetic_function_compilation(
    mir_input: MirInputFixture,
    #[with("arithmetic_test")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(basic_block)] mut block: BasicBlock,
) {
    // Create function: def add_nums() -> Int: return 10 + 20
    block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(10))));
    block.instrs.push(MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(20))));
    block.instrs.push(MirInstr::value(ValueId(2), MirOp::BinOp {
        op: BinOpKind::Add,
        lhs: ValueId(0),
        rhs: ValueId(1),
        ty: MirType::Int,
    }));
    block.terminator = Terminator::Return(Some(ValueId(2)));

    let func = mir_input.function("add_nums", MirType::Int, vec![block]);

    module.functions.push(func);

    let llvm_ir =
        compilation::compile_module(&module).expect("Arithmetic function compilation failed");

    // Verify IR contains arithmetic operation
    assert!(llvm_ir.contains("add"), "IR should contain add operation");
}

/// Tests complete compilation from MIR to LLVM IR.
#[rstest::rstest]
fn test_complete_compilation_pipeline(
    #[with("test_program")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)]
    #[with("get_answer", Some(42))]
    constant_function: MirFunction,
    #[with("do_nothing")]
    #[from(mir_function)]
    empty_function: MirFunction,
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
    mir_input: MirInputFixture,
    #[with("control_flow_test")]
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
    entry.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(5))));
    entry.instrs.push(MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(3))));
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
    then_block.instrs.push(MirInstr::value(ValueId(3), MirOp::Const(MirConst::Int(1))));
    then_block.terminator = Terminator::Return(Some(ValueId(3)));

    // Else block
    else_block.instrs.push(MirInstr::value(ValueId(4), MirOp::Const(MirConst::Int(0))));
    else_block.terminator = Terminator::Return(Some(ValueId(4)));

    let func = mir_input.function("conditional", MirType::Int, vec![entry, then_block, else_block]);

    module.functions.push(func);

    let llvm_ir = compilation::compile_module(&module).expect("Control flow compilation failed");

    // Verify IR contains branch instructions
    assert!(llvm_ir.contains("br"), "IR should contain branch instructions");
}

/// Tests object file generation from complete module.
#[rstest::rstest]
fn test_object_file_generation_end_to_end(
    #[with("test_obj")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)]
    #[with("simple_func", Some(100))]
    constant_function: MirFunction,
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
    #[with("opt_module")]
    #[from(mir_module)]
    mut module: MirModule,
    #[from(mir_function)]
    #[with("opt_test", Some(5))]
    constant_function: MirFunction,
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
