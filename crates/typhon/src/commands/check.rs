//! Check command implementation
//!
//! This module implements the type checking functionality without building:
//! Source → Parser → AST → Analyzer (Symbol Collection, Name Resolution, Type Checking)

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{fs, io};

use anyhow::{Context, Result};
use log::{info, warn};
use typhon_compiler::diagnostics::Diagnostics;
use typhon_compiler::pipeline::{Request, Target};
use walkdir::WalkDir;

/// Check one file and report errors independently of the logging filter.
fn check_single_file(file_path: &Path, verbose: bool, diagnostics: &Diagnostics) -> Result<usize> {
    let source = fs::read_to_string(file_path)
        .with_context(|| format!("Failed to read input file: {}", file_path.display()))?;
    let request = Request { path: file_path, source: &source, target: Target::Check };

    if verbose {
        info!("Parsing file: {}", file_path.display());
    }

    match request.compile() {
        Ok(compilation) => {
            if verbose {
                info!("✓ Type checking completed successfully");

                for warning in &compilation.warnings {
                    warn!("{}", diagnostics.format_warning(warning));
                }
            }

            Ok(0)
        }
        Err(errors) => {
            diagnostics.report(&mut io::stderr().lock(), file_path, &source, &errors)?;

            Ok(errors.len())
        }
    }
}

/// Check a single source file or directory without building.
///
/// ## Errors
///
/// Returns an error if input resolution, reading or diagnostic output fails.
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private command facade re-exports this handler only within the binary crate."
)]
pub(crate) fn execute(
    input: Option<PathBuf>,
    all: bool,
    verbose: bool,
    color: bool,
) -> Result<ExitCode> {
    let diagnostics = Diagnostics::new(color);
    let path = input.unwrap_or_else(|| PathBuf::from("."));

    if !path.is_file() && !path.is_dir() {
        anyhow::bail!("Input path '{}' is not a valid file or directory", path.display());
    }

    let files = resolve_input(&path, all)?;

    if files.is_empty() {
        if !all {
            anyhow::bail!(
                "Directory '{}' does not contain __main__.ty or __init__.ty",
                path.display()
            );
        }

        warn!("No .ty files found in directory: {}", path.display());
    }

    if verbose {
        info!("Found {} file(s) to check", files.len());
    }

    let mut errors = 0;
    let mut failed_files = 0;

    for file in &files {
        info!("Checking: {}", file.display());

        let count = check_single_file(file, verbose, &diagnostics)?;

        errors += count;
        failed_files += usize::from(count > 0);
    }

    if errors > 0 {
        diagnostics.summary(&mut io::stderr().lock(), errors, failed_files)?;

        return Ok(ExitCode::FAILURE);
    }

    info!("Files checked: {}. No errors found", files.len());

    Ok(ExitCode::SUCCESS)
}

/// Resolves which files to check based on input path and flags
fn resolve_input(path: &Path, all: bool) -> Result<Vec<PathBuf>> {
    let mut files = vec![];

    if path.try_exists().is_err() {
        anyhow::bail!("Input path '{}' is not a valid file or directory", path.display());
    }

    if path.is_file() {
        // Single file
        files.push(path.to_path_buf());

        return Ok(files);
    }

    if all {
        // Find all .ty files recursively
        for entry in WalkDir::new(path)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| !e.file_type().is_dir())
        {
            let path = entry.path();

            if let Some(extension) = path.extension()
                && extension == "ty"
            {
                files.push(path.to_path_buf());
            }
        }

        // Sort files for consistent output
        files.sort();
    } else {
        // Look for __main__.ty or __init__.ty
        let main_file = path.join("__main__.ty");

        if main_file.exists() && main_file.is_file() {
            files.push(main_file);

            return Ok(files);
        }

        let init_file = path.join("__init__.ty");

        if init_file.exists() && init_file.is_file() {
            files.push(init_file);

            return Ok(files);
        }
    }

    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::resolve_input;
    use crate::fixtures::temp_dir;

    #[rstest::rstest]
    fn test_resolve_files_all_flag(
        #[with(&["test1.ty", "test2.ty", "subdir/test3.ty"])] temp_dir: tempfile::TempDir,
    ) {
        let resolved = resolve_input(temp_dir.path(), true).unwrap();

        assert_eq!(resolved.len(), 3);
    }

    #[rstest::rstest]
    fn test_resolve_files_directory_with_main(
        #[with(&["__main__.ty"])] temp_dir: tempfile::TempDir,
    ) {
        let main_file = temp_dir.path().join("__main__.ty");
        let files = resolve_input(temp_dir.path(), false).unwrap();

        assert_eq!(files.len(), 1);
        assert_eq!(files[0], main_file);
    }

    #[rstest::rstest]
    fn test_resolve_files_single_file(#[with(&["test.ty"])] temp_dir: tempfile::TempDir) {
        let file_path = temp_dir.path().join("test.ty");
        let files = resolve_input(&file_path, false).unwrap();

        assert_eq!(files.len(), 1);
        assert_eq!(files[0], file_path);
    }
}
