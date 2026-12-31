//! Publish a finished compiler artifact at an explicit, caller-selected path.

use std::fs;
use std::io::{self, Error, Write as _};
use std::path::Path;

use tempfile::NamedTempFile;

use crate::pipeline::{Artifact, Request, Target};

fn prepare_directory<'path>(input: &Path, destination: &'path Path) -> io::Result<&'path Path> {
    let directory = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    fs::create_dir_all(directory).map_err(|error| {
        Error::new(
            error.kind(),
            format!("Failed to create output directory: {}: {error}", directory.display()),
        )
    })?;

    if destination.try_exists()? {
        if input.canonicalize()? == destination.canonicalize()? {
            return Err(Error::other(format!(
                "Output would overwrite the input file: {}",
                input.display()
            )));
        }

        if !destination.is_file() {
            return Err(Error::other(format!(
                "Failed to write output file: {} is not a regular file",
                destination.display()
            )));
        }
    }

    Ok(directory)
}

/// Link a native object or write verified IR without replacing the destination on failure.
///
/// The caller selects the destination. Compilation itself performs no file output.
///
/// ## Errors
///
/// Rejects mismatched artifacts, input aliases and non-file destinations. Reports failures
/// creating the output directory, linking the executable or publishing the completed file.
pub fn publish(request: &Request<'_>, artifact: &Artifact, destination: &Path) -> io::Result<()> {
    match (request.target, artifact) {
        (Target::Native { .. }, Artifact::Native(object)) => {
            prepare_directory(request.path, destination)?;

            object.link(destination).map_err(|error| {
                Error::other(format!(
                    "Failed to link executable: {}: {error}",
                    destination.display()
                ))
            })
        }
        (Target::LlvmIr { .. }, Artifact::LlvmIr(ir)) => {
            let directory = prepare_directory(request.path, destination)?;

            write_ir(directory, destination, ir)
        }
        _ => Err(Error::other("Compiler did not return the requested artifact")),
    }
}

fn write_ir(directory: &Path, destination: &Path, ir: &str) -> io::Result<()> {
    let mut temporary = NamedTempFile::new_in(directory).map_err(|error| {
        Error::new(
            error.kind(),
            format!("Failed to create output for {}: {error}", destination.display()),
        )
    })?;

    temporary.write_all(ir.as_bytes())?;
    temporary.persist(destination).map_err(|error| {
        Error::new(
            error.error.kind(),
            format!("Failed to write output file: {}: {error}", destination.display()),
        )
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::publish;
    use crate::pipeline::{Artifact, Request, Target};

    #[test]
    fn invalid_artifact_does_not_create_directories() {
        let directory = tempfile::tempdir().unwrap();
        let request = Request { path: Path::new("input.ty"), source: "", target: Target::Check };
        let output = directory.path().join("dist/app");

        assert!(publish(&request, &Artifact::Checked, &output).is_err());
        assert!(!directory.path().join("dist").exists());
    }
}
