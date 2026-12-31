//! One direct compiler invocation in a fresh working directory.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

pub(crate) struct InvocationFixture {
    directory: TempDir,
}

impl InvocationFixture {
    pub(crate) fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tyc"));

        command.current_dir(self.root());

        command
    }

    pub(crate) fn root(&self) -> &Path {
        self.directory.path()
    }

    pub(crate) fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap()
    }
}

#[rstest::fixture]
pub(crate) fn invocation(
    #[default("example.ty")] name: &str,
    #[default(include_str!("data/main.ty"))] source: &str,
) -> InvocationFixture {
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join(name);

    fs::create_dir_all(input.parent().unwrap()).unwrap();
    fs::write(input, source).unwrap();

    InvocationFixture { directory }
}
