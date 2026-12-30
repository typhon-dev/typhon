//! MIR module compilation, object emission, and system linking.

use std::fs::{self, File};
use std::io::Write as _;
use std::path::Path;
use std::process::Command;

use inkwell::context::Context;
use inkwell::targets::{
    CodeModel,
    FileType,
    InitializationConfig,
    RelocMode,
    Target as LlvmTarget,
    TargetMachine,
    TargetTriple,
};
use typhon_mir::module::MirModule;

use crate::context::CodegenContext;
use crate::error::{CodegenError, CodegenResult};
use crate::target::Target;
use crate::{functions, object_layout, runtime};

/// Compiles a MIR module to LLVM IR.
///
/// This is the main entry point for code generation. It creates an LLVM module,
/// translates all functions from MIR to LLVM IR, and returns the complete module
/// as a string containing LLVM IR.
///
/// ## Arguments
///
/// * `mir_module` - The MIR module to compile
///
/// ## Errors
///
/// Returns error if LLVM initialization fails, type translation fails,
/// or function generation fails.
///
/// ## Example
///
/// ```rust,no_run
/// use typhon_codegen_llvm::compilation;
/// use typhon_mir::module::MirModule;
///
/// # fn example(mir_module: MirModule) -> Result<(), Box<dyn std::error::Error>> {
/// let llvm_ir = compilation::compile_module(&mir_module)?;
/// println!("{}", llvm_ir);
/// # Ok(())
/// # }
/// ```
pub fn compile_module(mir_module: &MirModule) -> CodegenResult<String> {
    // Initialize LLVM
    LlvmTarget::initialize_native(&InitializationConfig::default())
        .map_err(CodegenError::LlvmInitError)?;

    // Create LLVM context and module
    let context = Context::create();
    let module = context.create_module(&mir_module.name);
    let builder = context.create_builder();

    // Create codegen context
    let mut ctx = CodegenContext::new(&context, module, builder);

    // Declare object types
    object_layout::declare_object_types(&mut ctx);

    // Declare runtime functions
    runtime::declare_runtime_functions(&mut ctx)?;

    // Compile each function
    for mir_func in &mir_module.functions {
        functions::generate_function(&mut ctx, mir_func)?;
    }

    // Verify module
    if let Err(err) = ctx.module.verify() {
        return Err(CodegenError::InvalidModule(err.to_string()));
    }

    // Return LLVM IR as string
    Ok(ctx.module.print_to_string().to_string())
}

/// Compiles a MIR module to an executable file.
///
/// Emits an object file and invokes the system linker. The caller must provide an entry point
/// and arrange for any required runtime libraries through [`Target::linker_args`]. This helper
/// does not check that external definitions match the generated declarations.
///
/// ## Arguments
///
/// * `mir_module` - The MIR module to compile
/// * `target` - Target configuration for compilation
/// * `output_path` - Path where the executable will be written
///
/// ## Errors
///
/// Returns error if compilation fails, linking fails, or file I/O fails.
///
/// ## Example
///
/// ```rust,no_run
/// use std::path::Path;
///
/// use typhon_codegen_llvm::compilation;
/// use typhon_codegen_llvm::target::Target;
/// use typhon_mir::module::MirModule;
///
/// # fn example(mir_module: MirModule) -> Result<(), Box<dyn std::error::Error>> {
/// let target = Target::default();
/// compilation::compile_to_executable(&mir_module, &target, Path::new("my_program"))?;
/// # Ok(())
/// # }
/// ```
pub fn compile_to_executable(
    mir_module: &MirModule,
    target: &Target,
    output_path: &Path,
) -> CodegenResult<()> {
    // Compile to object file in memory
    let object_data = compile_to_object_file(mir_module, target)?;

    // Write object file to temporary location
    let temp_obj = output_path.with_extension("o");
    let mut file = File::create(&temp_obj).map_err(|error| {
        CodegenError::LinkingError(format!("Failed to write object file: {error}"))
    })?;

    file.write_all(&object_data).map_err(|error| {
        CodegenError::LinkingError(format!("Failed to write object file: {error}"))
    })?;

    // Determine system linker
    let linker = if cfg!(target_os = "macos") {
        "clang"
    } else if cfg!(target_os = "linux") {
        "gcc"
    } else if cfg!(target_os = "windows") {
        "link.exe"
    } else {
        "ld"
    };

    // Link with system linker
    let mut cmd = Command::new(linker);

    cmd.arg(&temp_obj).arg("-o").arg(output_path);

    // Add additional linker arguments
    for arg in &target.linker_args {
        cmd.arg(arg);
    }

    let output = cmd
        .output()
        .map_err(|err| CodegenError::LinkingError(format!("Failed to run linker: {err}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);

        return Err(CodegenError::LinkingError(format!("Linker failed: {stderr}")));
    }

    // Clean up temporary object file
    drop(fs::remove_file(&temp_obj));

    Ok(())
}

/// Compiles a MIR module to an object file.
///
/// This function performs complete compilation from MIR to native object code,
/// including LLVM IR generation, optimization, and object file emission.
/// Returns the object file contents as a byte vector.
///
/// ## Arguments
///
/// * `mir_module` - The MIR module to compile
/// * `target` - Target configuration for compilation
///
/// ## Errors
///
/// Returns error if compilation fails, target initialization fails,
/// or object file generation fails.
///
/// ## Example
///
/// ```rust,no_run
/// use typhon_codegen_llvm::compilation;
/// use typhon_codegen_llvm::target::Target;
/// use typhon_mir::module::MirModule;
///
/// # fn example(mir_module: MirModule) -> Result<(), Box<dyn std::error::Error>> {
/// let target = Target::default();
/// let object_data = compilation::compile_to_object_file(&mir_module, &target)?;
/// std::fs::write("output.o", &object_data)?;
/// # Ok(())
/// # }
/// ```
pub fn compile_to_object_file(mir_module: &MirModule, target: &Target) -> CodegenResult<Vec<u8>> {
    // Initialize LLVM
    LlvmTarget::initialize_all(&InitializationConfig::default());

    // Create LLVM context and module
    let context = Context::create();
    let module = context.create_module(&mir_module.name);
    let builder = context.create_builder();

    // Create codegen context
    let mut ctx = CodegenContext::new(&context, module, builder);

    // Declare object types and runtime
    object_layout::declare_object_types(&mut ctx);
    runtime::declare_runtime_functions(&mut ctx)?;

    // Compile functions
    for mir_func in &mir_module.functions {
        functions::generate_function(&mut ctx, mir_func)?;
    }

    // Verify module
    if let Err(err) = ctx.module.verify() {
        return Err(CodegenError::InvalidModule(err.to_string()));
    }

    // Get target triple
    let target_triple = target
        .triple
        .as_ref()
        .map_or_else(TargetMachine::get_default_triple, |triple| TargetTriple::create(triple));
    let llvm_target = LlvmTarget::from_triple(&target_triple)
        .map_err(|e| CodegenError::TargetInitError(e.to_string()))?;

    // Create target machine
    let target_machine = llvm_target
        .create_target_machine(
            &target_triple,
            &target.cpu,
            &target.features,
            target.opt_level,
            RelocMode::Default,
            CodeModel::Default,
        )
        .ok_or_else(|| {
            CodegenError::TargetInitError("Failed to create target machine".to_string())
        })?;

    // Emit object file to memory buffer and return as Vec<u8>
    let buffer = target_machine
        .write_to_memory_buffer(&ctx.module, FileType::Object)
        .map_err(|e| CodegenError::ObjectEmission(e.to_string()))?;

    Ok(buffer.as_slice().to_vec())
}
