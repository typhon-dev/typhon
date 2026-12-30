//! Resolve a source file and write the compiler's verified LLVM IR.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use log::{debug, info, warn};
use tempfile::NamedTempFile;
use typhon_compiler::pipeline::{Artifact, Request, Target};

use super::diagnostics;

/// Determine the output path based on input, explicit output, and `emit_llvm` flag
fn determine_output_path(input: &Path, output: Option<PathBuf>, emit_llvm: bool) -> PathBuf {
    if let Some(path) = output {
        return path;
    }

    // Generate default output path based on input
    let mut output_path = input.to_path_buf();

    if emit_llvm {
        output_path.set_extension("ll");
    } else {
        // For executable, remove extension
        output_path.set_extension("");
    }

    output_path
}

/// Build a Typhon project or file
///
/// ## Errors
///
/// Returns an error if input resolution, source reading, compilation, optimization, or output
/// writing fails.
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
    emit_llvm: bool,
    opt_level: u8,
    release: bool,
    _verbose: bool,
    module: Option<&str>,
) -> Result<()> {
    let input_path = input.unwrap_or_else(|| PathBuf::from("."));

    // Resolve the actual file to compile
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
    let request =
        Request { path: &source_file, source: &source, target: Target::LlvmIr { opt_level } };
    let compilation = match request.compile() {
        Ok(result) => result,
        Err(errors) => {
            diagnostics::report(&source_file, &source, &errors)?;

            anyhow::bail!("Compilation failed with {} error(s)", errors.len());
        }
    };
    let Artifact::LlvmIr(ir) = compilation.artifact else {
        anyhow::bail!("Compiler returned no LLVM IR");
    };
    let output_path = determine_output_path(&source_file, output, emit_llvm);

    if output_path.try_exists()? && source_file.canonicalize()? == output_path.canonicalize()? {
        anyhow::bail!("Output would overwrite the input file: {}", source_file.display());
    }

    // Publish only complete IR. A failed write must leave an earlier successful build intact.
    let directory = output_path.parent().unwrap_or_else(|| Path::new("."));
    let mut temporary = NamedTempFile::new_in(directory)
        .with_context(|| format!("Failed to create output for {}", output_path.display()))?;

    temporary.write_all(ir.as_bytes())?;
    drop(
        temporary
            .persist(&output_path)
            .with_context(|| format!("Failed to write output file: {}", output_path.display()))?,
    );

    if !emit_llvm {
        warn!("Full executable generation not yet implemented; emitted LLVM IR instead");
    }

    info!("LLVM IR written to: {}", output_path.display());

    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_determine_output_path_executable() {
        let input = PathBuf::from("test.ty");

        // Test default executable output
        assert_eq!(determine_output_path(&input, None, false), PathBuf::from("test"));
    }

    #[test]
    fn test_determine_output_path_llvm() {
        let input = PathBuf::from("test.ty");

        // Test explicit output
        let explicit = Some(PathBuf::from("custom.ll"));

        assert_eq!(determine_output_path(&input, explicit, true), PathBuf::from("custom.ll"));

        // Test default LLVM IR output
        assert_eq!(determine_output_path(&input, None, true), PathBuf::from("test.ll"));
    }
}
