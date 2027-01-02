//! MIR module compilation, object emission, and system linking.

use std::fs;
use std::path::Path;
use std::process::Command;

use inkwell::OptimizationLevel;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::targets::{
    CodeModel,
    FileType,
    InitializationConfig,
    RelocMode,
    Target as LlvmTarget,
    TargetMachine,
    TargetTriple,
};
use typhon_mir::function::MirFunction;
use typhon_mir::module::MirModule;
use typhon_mir::types::MirType;

use crate::context::{CodegenContext, Representation};
use crate::error::{CodegenError, CodegenResult};
use crate::target::Target;
use crate::{functions, native, object_layout, runtime};

#[derive(Clone, Copy)]
enum Translation<'mir> {
    Entry(&'mir MirFunction),
    Library(&'mir MirModule, &'mir ModulePlan),
}

#[derive(Debug)]
struct FunctionPlan {
    name: String,
    params: Vec<MirType>,
    representation: Representation,
    return_type: MirType,
}

/// Function layouts chosen before optimization can remove an unsupported operation.
///
/// Retain this plan across MIR passes so folding a constant cannot change the calling convention.
#[derive(Debug)]
pub struct ModulePlan {
    functions: Vec<FunctionPlan>,
}

impl ModulePlan {
    /// Choose layouts for an unoptimized module without requiring a standalone entry.
    #[must_use]
    pub fn new(module: &MirModule) -> Self {
        let functions = module
            .functions
            .iter()
            .map(|function| FunctionPlan {
                name: function.name.clone(),
                params: function.params.iter().map(|param| param.ty.clone()).collect(),
                representation: Representation::for_function(function),
                return_type: function.return_type.clone(),
            })
            .collect();

        Self { functions }
    }

    /// Emit verified IR after optimizing the same module.
    ///
    /// ## Errors
    ///
    /// Rejects changed functions or signatures, a lost native proof or a translation failure.
    pub fn compile_ir(&self, module: &MirModule) -> CodegenResult<String> {
        if self.functions.len() != module.functions.len() {
            return Err(CodegenError::InvalidModule(
                "optimization changed the function list".into(),
            ));
        }

        for (plan, function) in self.functions.iter().zip(&module.functions) {
            if plan.name != function.name
                || plan.return_type != function.return_type
                || plan.params.iter().ne(function.params.iter().map(|param| &param.ty))
            {
                return Err(CodegenError::InvalidModule(format!(
                    "optimization changed the name or signature of {}",
                    plan.name
                )));
            }

            if plan.representation == Representation::Native {
                native::validate_function(function)?;
            }
        }

        emit_ir(module, self)
    }
}

/// Verified host object code with a process entry point, ready for atomic publication.
#[derive(Debug)]
pub struct NativeObject {
    bytes: Vec<u8>,
}

impl NativeObject {
    /// Link the object beside the destination and replace the output only on success.
    ///
    /// ## Errors
    ///
    /// Returns an error if the host driver, temporary storage or final rename fails.
    pub fn link(&self, destination: &Path) -> CodegenResult<()> {
        link_object(&self.bytes, host_driver(), &[], destination)
    }
}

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
    emit_ir(mir_module, &ModulePlan::new(mir_module))
}

/// Compile an analyzed standalone entry into a host object without the Typhon runtime.
///
/// ## Errors
///
/// Rejects unsupported hosts, optimization levels outside 0–3, unsupported entry MIR,
/// and failures in LLVM verification or object emission.
pub fn compile_native(entry: &MirFunction, opt_level: u8) -> CodegenResult<NativeObject> {
    if !cfg!(any(target_os = "macos", target_os = "linux")) {
        return Err(CodegenError::TargetError("native builds require macOS or Linux".to_owned()));
    }

    let opt_level = match opt_level {
        0 => OptimizationLevel::None,
        1 => OptimizationLevel::Less,
        2 => OptimizationLevel::Default,
        3 => OptimizationLevel::Aggressive,
        _ => return Err(CodegenError::TargetError("expected optimization level 0–3".to_owned())),
    };
    let target = Target { opt_level, ..Target::default() };

    LlvmTarget::initialize_native(&InitializationConfig::default())
        .map_err(CodegenError::LlvmInitError)?;

    let context = Context::create();
    let module = translate_module(&context, Translation::Entry(entry))?;
    let bytes = emit_object(&module, &target)?;

    Ok(NativeObject { bytes })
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

    link_object(&object_data, host_driver(), &target.linker_args, output_path)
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
    let plan = ModulePlan::new(mir_module);
    let module = translate_module(&context, Translation::Library(mir_module, &plan))?;

    emit_object(&module, target)
}

fn emit_ir(mir_module: &MirModule, plan: &ModulePlan) -> CodegenResult<String> {
    // Initialize LLVM
    LlvmTarget::initialize_native(&InitializationConfig::default())
        .map_err(CodegenError::LlvmInitError)?;

    // Create LLVM context and module
    let context = Context::create();
    let module = translate_module(&context, Translation::Library(mir_module, plan))?;

    Ok(module.print_to_string().to_string())
}

fn emit_object(module: &Module<'_>, target: &Target) -> CodegenResult<Vec<u8>> {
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
        .write_to_memory_buffer(module, FileType::Object)
        .map_err(|e| CodegenError::ObjectEmission(e.to_string()))?;

    Ok(buffer.as_slice().to_vec())
}

fn host_driver() -> &'static Path {
    let linker = if cfg!(target_os = "macos") {
        "clang"
    } else if cfg!(target_os = "linux") {
        "gcc"
    } else if cfg!(target_os = "windows") {
        "link.exe"
    } else {
        "ld"
    };

    Path::new(linker)
}

/// Isolate both intermediate files on the destination filesystem for a single final rename.
fn link_object(
    bytes: &[u8],
    driver: &Path,
    arguments: &[String],
    destination: &Path,
) -> CodegenResult<()> {
    let parent = destination.parent().unwrap_or_else(|| Path::new("."));
    let workspace = tempfile::tempdir_in(parent)?;
    let object = workspace.path().join("module.o");
    let executable = workspace.path().join("program");

    fs::write(&object, bytes)?;

    let output = Command::new(driver)
        .arg(&object)
        .args(arguments)
        .arg("-o")
        .arg(&executable)
        .output()
        .map_err(|error| {
            CodegenError::LinkingError(format!("Failed to run {}: {error}", driver.display()))
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);

        return Err(CodegenError::LinkingError(format!(
            "{} failed ({}): {stderr}",
            driver.display(),
            output.status
        )));
    }

    fs::rename(executable, destination).map_err(|error| {
        CodegenError::LinkingError(format!("Failed to publish {}: {error}", destination.display()))
    })
}

fn translate_module<'ctx>(
    context: &'ctx Context,
    unit: Translation<'_>,
) -> CodegenResult<Module<'ctx>> {
    let name = match unit {
        Translation::Library(module, _) => &module.name,
        Translation::Entry(entry) => &entry.name,
    };
    let mut ctx =
        CodegenContext::new(context, context.create_module(name), context.create_builder());

    match unit {
        Translation::Entry(entry) => functions::generate_entry(&mut ctx, entry)?,
        Translation::Library(module, plan) => {
            if plan.functions.iter().any(|f| f.representation == Representation::Runtime) {
                object_layout::declare_object_types(&mut ctx);
                runtime::declare_runtime_functions(&mut ctx)?;
            }

            for (function, layout) in module.functions.iter().zip(&plan.functions) {
                functions::generate_with_representation(&mut ctx, function, layout.representation)?;
            }
        }
    }

    ctx.module.verify().map_err(|err| CodegenError::InvalidModule(err.to_string()))?;

    Ok(ctx.module)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::link_object;
    use crate::error::CodegenError;

    #[test]
    fn missing_driver_reports_path_and_cleans_intermediates() {
        let directory = tempfile::tempdir().unwrap();
        let driver = directory.path().join("absent driver");
        let output = directory.path().join("program");
        let error = link_object(b"object", &driver, &[], &output).unwrap_err();

        assert!(matches!(error, CodegenError::LinkingError(_)));
        assert!(error.to_string().contains("absent driver"));
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
    }
}
