//! Source inputs compiled through the same request boundary as the CLI.

use std::path::Path;
use std::sync::Arc;

use typhon_ast::node::AnyNode;
use typhon_compiler::pipeline::{Artifact, Diagnostic, Request, Target};
use typhon_mir::module::MirModule;
use typhon_parser::parser::Parser;
use typhon_source::types::SourceManager;

/// A source module with a stable identity across independent compilation requests.
pub(crate) struct ProgramFixture {
    source: &'static str,
}

impl ProgramFixture {
    /// Inspect the parser's root only when the test specifically covers the AST boundary.
    pub(crate) fn assert_module_root(&self) {
        let mut sources = SourceManager::new();
        let file = sources.add_file("test_module.ty".to_owned(), self.source.to_owned());
        let mut parser = Parser::new(self.source, file, Arc::new(sources));
        let root = parser.parse_module().expect("valid module");

        assert!(!parser.diagnostics().has_errors());
        assert!(matches!(
            parser.ast().get_node(root).map(|node| &node.data),
            Some(AnyNode::Module(_))
        ));
    }

    pub(crate) fn compile(&self, target: Target) -> Result<Artifact, Vec<Diagnostic>> {
        Request { path: Path::new("test_module.ty"), source: self.source, target }
            .compile()
            .map(|result| result.artifact)
    }

    pub(crate) fn llvm_ir(&self) -> String {
        let Artifact::LlvmIr(ir) = self.compile(Target::LlvmIr { opt_level: 0 }).unwrap() else {
            panic!("expected verified LLVM IR");
        };

        ir
    }

    pub(crate) fn mir(&self) -> MirModule {
        let Artifact::Mir(module) = self.compile(Target::Mir).unwrap() else {
            panic!("expected unoptimized MIR");
        };

        *module
    }
}

/// Select the module text without reading files at test execution time.
#[rstest::fixture]
pub(crate) fn program(#[default("")] source: &'static str) -> ProgramFixture {
    ProgramFixture { source }
}
