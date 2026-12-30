//! Isolated input and working directory for each CLI invocation.

use std::path::PathBuf;

use tempfile::TempDir;

/// Keep the working directory alive for the duration of the test.
pub(crate) struct ProjectFixture {
    /// Process working directory.
    pub(crate) directory: TempDir,
    /// Absolute path of the selected input.
    pub(crate) input: PathBuf,
}

/// Select the module filename without creating its contents.
#[rstest::fixture]
pub(crate) fn project(#[default("program.ty")] name: &str) -> ProjectFixture {
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join(name);

    ProjectFixture { directory, input }
}
