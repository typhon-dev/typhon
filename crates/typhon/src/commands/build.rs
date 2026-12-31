//! Build an executable or explicitly requested LLVM IR.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use log::{debug, info};
use tempfile::NamedTempFile;
use typhon_compiler::pipeline::{Artifact, Request, Target};

use super::diagnostics::Diagnostics;

/// Preserve the complete source stem, including dots before the final extension.
fn determine_output_path(
    input: &Path,
    output: Option<PathBuf>,
    out_dir: Option<PathBuf>,
    emit_llvm: bool,
    release: bool,
) -> PathBuf {
    output.unwrap_or_else(|| {
        let directory = out_dir.unwrap_or_else(|| {
            let profile = if release { "release" } else { "debug" };

            input.with_file_name("target").join(profile)
        });

        directory.join(input.file_name().unwrap_or_default()).with_extension(if emit_llvm {
            "ll"
        } else {
            ""
        })
    })
}

/// Build a Typhon project or file
///
/// ## Errors
///
/// Returns an error if input resolution, source reading, or writing output fails. Reported compiler
/// diagnostics return a failure exit status.
#[expect(
    clippy::too_many_arguments,
    reason = "The handler preserves the build command option contract."
)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(
    input: Option<PathBuf>,
    output: Option<PathBuf>,
    out_dir: Option<PathBuf>,
    emit_llvm: bool,
    opt_level: u8,
    release: bool,
    module: Option<&str>,
    color: bool,
) -> Result<ExitCode> {
    let diagnostics = Diagnostics::new(color);
    let input_path = input.unwrap_or_else(|| PathBuf::from("."));

    if !emit_llvm
        && (module.is_some()
            || input_path.is_dir()
            || input_path.extension().is_none_or(|ext| ext != "ty"))
    {
        anyhow::bail!(
            "Native builds require an explicit ordinary .ty file; package and module discovery is not supported"
        );
    }

    let source_file = resolve_input_file(&input_path, module)?;

    info!("Building: {}", source_file.display());

    if let Some(ref out) = output {
        debug!("Output: {}", out.display());
    }

    debug!("Optimization level: {opt_level}");
    debug!("Release mode: {release}");
    debug!("Emit LLVM IR: {emit_llvm}");

    let source = fs::read_to_string(&source_file)
        .with_context(|| format!("Failed to read input file: {}", source_file.display()))?;
    let target =
        if emit_llvm { Target::LlvmIr { opt_level } } else { Target::Native { opt_level } };
    let request = Request { path: &source_file, source: &source, target };
    let compilation = match request.compile() {
        Ok(result) => result,
        Err(errors) => {
            diagnostics.report(&source_file, &source, &errors)?;

            return Ok(diagnostics.failure(errors.len(), 1)?);
        }
    };
    let output_path = determine_output_path(&source_file, output, out_dir, emit_llvm, release);
    let directory = output_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    fs::create_dir_all(directory)
        .with_context(|| format!("Failed to create output directory: {}", directory.display()))?;

    if output_path.try_exists()? {
        if source_file.canonicalize()? == output_path.canonicalize()? {
            anyhow::bail!("Output would overwrite the input file: {}", source_file.display());
        }

        if !output_path.is_file() {
            anyhow::bail!(
                "Failed to write output file: {} is not a regular file",
                output_path.display()
            );
        }
    }

    match compilation.artifact {
        Artifact::Native(object) if !emit_llvm => object
            .link(&output_path)
            .with_context(|| format!("Failed to link executable: {}", output_path.display()))?,
        Artifact::LlvmIr(ir) if emit_llvm => write_ir(directory, &output_path, &ir)?,
        _ => anyhow::bail!("Compiler did not return the requested artifact"),
    }

    info!("Output written to: {}", output_path.display());

    Ok(ExitCode::SUCCESS)
}

/// Resolve the input file from a path and optional module specifier
///
/// Supports:
///
/// - Direct file path: `file.ty` → `file.ty`
/// - Directory with `__main__.ty`: `dir/` → `dir/__main__.ty`
/// - Directory with `__init__.ty`: `dir/` → `dir/__init__.ty`
/// - Module path: `-m path.to.module` → `path/to/module.ty` or `path/to/module/__init__.ty`
fn resolve_input_file(path: &Path, module: Option<&str>) -> Result<PathBuf> {
    // If a module path is provided, convert it to a file path
    if let Some(mod_path) = module {
        let file_path = PathBuf::from(mod_path.replace('.', "/"));

        // Try module.ty first
        let ty_file = file_path.with_extension("ty");

        if ty_file.exists() && ty_file.is_file() {
            return Ok(ty_file);
        }

        // Try module/__init__.ty
        let init_file = file_path.join("__init__.ty");

        if init_file.exists() && init_file.is_file() {
            return Ok(init_file);
        }

        anyhow::bail!(
            "Module '{}' not found. Tried:\n  - {}\n  - {}",
            mod_path,
            ty_file.display(),
            init_file.display()
        );
    }

    // If it's a file, use it directly
    if path.is_file() {
        return Ok(path.to_path_buf());
    }

    // If it's a directory, look for __main__.ty or __init__.ty
    if path.is_dir() {
        let main_file = path.join("__main__.ty");

        if main_file.exists() && main_file.is_file() {
            return Ok(main_file);
        }

        let init_file = path.join("__init__.ty");

        if init_file.exists() && init_file.is_file() {
            return Ok(init_file);
        }

        anyhow::bail!("Directory '{}' does not contain __main__.ty or __init__.ty", path.display());
    }

    anyhow::bail!("Input path '{}' is not a valid file or directory", path.display());
}

/// Publish only complete IR, preserving earlier builds on write failure.
fn write_ir(directory: &Path, output_path: &Path, ir: &str) -> Result<()> {
    let mut temporary = NamedTempFile::new_in(directory)
        .with_context(|| format!("Failed to create output for {}", output_path.display()))?;

    temporary.write_all(ir.as_bytes())?;
    drop(
        temporary
            .persist(output_path)
            .with_context(|| format!("Failed to write output file: {}", output_path.display()))?,
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_determine_output_path_executable() {
        let input = PathBuf::from("test.ty");

        // Test default executable output
        assert_eq!(
            determine_output_path(&input, None, None, false, false),
            PathBuf::from("target/debug/test")
        );
    }

    #[test]
    fn test_determine_output_path_llvm() {
        let input = PathBuf::from("test.ty");

        // Test explicit output
        let explicit = Some(PathBuf::from("custom.ll"));

        assert_eq!(
            determine_output_path(&input, explicit, None, true, false),
            PathBuf::from("custom.ll")
        );

        // Test default LLVM IR output
        assert_eq!(
            determine_output_path(&input, None, None, true, false),
            PathBuf::from("target/debug/test.ll")
        );
    }
}
