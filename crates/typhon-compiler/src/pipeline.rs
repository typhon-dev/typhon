//! Single-module compilation. Stage contexts borrow one another only during a request.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use typhon_analyzer::analysis::{self, DeadCodeWarning};
use typhon_analyzer::error::SemanticError;
use typhon_ast::modules::Module;
use typhon_codegen_llvm::compilation::{self, ModulePlan, NativeObject};
use typhon_mir::module::MirModule;
use typhon_mir::validation;
use typhon_mir_builder::context::LoweringContext;
use typhon_mir_builder::error::LoweringError;
use typhon_mir_optimizer::config::OptimizerConfig;
use typhon_mir_optimizer::optimization;
use typhon_parser::diagnostics::{Diagnostic as ParseDiagnostic, DiagnosticLevel};
use typhon_parser::parser::Parser;
use typhon_source::types::{SourceManager, Span};

/// Owned result of the requested stopping point.
#[derive(Debug)]
pub enum Artifact {
    /// Validation succeeded without generating code.
    Checked,
    /// Verified LLVM IR, not a linked executable.
    LlvmIr(String),
    /// Unoptimized MIR with semantic analysis available during lowering.
    Mir(Box<MirModule>),
    /// Runtime-independent host object. The caller chooses where to link it.
    Native(NativeObject),
}

/// Stage that rejected a compilation request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Name, typing or semantic validation error.
    Analysis,
    /// LLVM translation or verification failure.
    Codegen,
    /// Unsupported syntax or invalid lowering state.
    Lowering,
    /// Explicitly requested MIR optimization failed.
    Optimization,
    /// Invalid source, including errors recovered by the parser.
    Parsing,
}

/// Last stage to run for a module.
#[derive(Clone, Copy, Debug)]
pub enum Target {
    /// Stop after analysis.
    Check,
    /// Generate LLVM IR. Level zero skips all experimental MIR passes.
    LlvmIr {
        /// Existing CLI optimization level; levels above two select level three.
        opt_level: u8,
    },
    /// Stop after lowering, before optimization.
    Mir,
    /// Compile a standalone function entry without running experimental MIR passes.
    Native {
        /// LLVM host machine optimization level, from zero through three.
        opt_level: u8,
    },
}

/// Successful output and nonfatal analysis findings.
#[derive(Debug)]
pub struct Compilation {
    /// Output to inspect or write.
    pub artifact: Artifact,
    /// Nonfatal findings from semantic validation.
    pub warnings: Vec<DeadCodeWarning>,
}

/// A stage error relative to the request's source, independent of CLI rendering.
#[derive(Debug)]
pub struct Diagnostic {
    /// Message from the owning stage.
    pub message: String,
    /// Byte offsets in the input when supplied by the stage.
    pub span: Option<Span>,
    /// Stage that reported the failure.
    pub stage: Stage,
}

impl From<&ParseDiagnostic> for Diagnostic {
    fn from(error: &ParseDiagnostic) -> Self {
        Self {
            message: error.message.clone(),
            span: Some(error.span.into()),
            stage: Stage::Parsing,
        }
    }
}

impl From<&SemanticError> for Diagnostic {
    fn from(error: &SemanticError) -> Self {
        Self { message: error.to_string(), span: error.span(), stage: Stage::Analysis }
    }
}

/// Source and stopping point for one compilation. No file is opened by the compiler.
#[derive(Debug)]
pub struct Request<'input> {
    /// Source identity for module naming and parser locations.
    pub path: &'input Path,
    /// Complete UTF-8 module contents.
    pub source: &'input str,
    /// Requested output.
    pub target: Target,
}

impl Request<'_> {
    /// Parse and analyze once, then produce only the requested output.
    ///
    /// ## Errors
    ///
    /// Returns diagnostics from the first failed stage. No partial artifact escapes.
    pub fn compile(&self) -> Result<Compilation, Vec<Diagnostic>> {
        let mut sources = SourceManager::new();
        let id = sources.add_file_with_path(
            self.path.display().to_string(),
            self.path.to_owned(),
            self.source.to_owned(),
        );
        let mut parser = Parser::new(self.source, id, Arc::new(sources));
        let root = parser
            .parse_module()
            .map_err(|err| vec![Diagnostic::from(&ParseDiagnostic::from(err))])?;

        if parser.diagnostics().has_errors() {
            return Err(parser
                .diagnostics()
                .diagnostics()
                .iter()
                .filter(|diagnostic| diagnostic.level == DiagnosticLevel::Error)
                .map(Diagnostic::from)
                .collect());
        }

        let ast = parser.ast();
        let analysis = analysis::analyze_module(ast, root)
            .map_err(|errors| errors.iter().map(Diagnostic::from).collect::<Vec<_>>())?;
        let warnings = analysis.warnings().to_vec();

        if matches!(self.target, Target::Check) {
            return Ok(Compilation { artifact: Artifact::Checked, warnings });
        }

        let name = self.path.file_stem().and_then(OsStr::to_str).unwrap_or("module");
        let mut lowering = LoweringContext::new_with_semantics(ast, name.to_owned(), &analysis);

        if let Target::Native { opt_level } = self.target {
            let entry = analysis::validate_entry(ast, root, &analysis)
                .map_err(|error| vec![Diagnostic::from(&error)])?;
            let span = ast.get_node(entry).map(|node| node.span);

            // With no module initialization or native calls, only this declaration is reachable.
            lowering.lower_function(entry).map_err(|error| lowering_failure(&error))?;

            let [function] = lowering.module().functions.as_slice() else {
                return Err(vec![Diagnostic {
                    message: "Expected one standalone entry function".to_owned(),
                    span,
                    stage: Stage::Lowering,
                }]);
            };
            let object = compilation::compile_native(function, opt_level).map_err(|error| {
                vec![Diagnostic { message: error.to_string(), span, stage: Stage::Codegen }]
            })?;

            return Ok(Compilation { artifact: Artifact::Native(object), warnings });
        }

        lowering.lower_as::<Module>(root).map_err(|error| lowering_failure(&error))?;

        let mut module = lowering.build();
        let Target::LlvmIr { opt_level } = self.target else {
            validate_lowered_values(&module)?;

            return Ok(Compilation { artifact: Artifact::Mir(Box::new(module)), warnings });
        };
        let ir = if opt_level > 0 {
            // Check before a pass can erase a dangling operand along with a dead instruction.
            validate_lowered_values(&module)?;

            let plan = ModulePlan::new(&module);
            let config = match opt_level {
                1 => OptimizerConfig::level1(),
                2 => OptimizerConfig::level2(),
                _ => OptimizerConfig::level3(),
            };

            optimization::optimize_module_with_config(&mut module, &config).map_err(|error| {
                vec![Diagnostic {
                    message: error.to_string(),
                    span: None,
                    stage: Stage::Optimization,
                }]
            })?;

            plan.compile_ir(&module)
        } else {
            compilation::compile_module(&module)
        }
        .map_err(|error| {
            vec![Diagnostic { message: error.to_string(), span: None, stage: Stage::Codegen }]
        })?;

        Ok(Compilation { artifact: Artifact::LlvmIr(ir), warnings })
    }
}

fn lowering_failure(error: &LoweringError) -> Vec<Diagnostic> {
    vec![Diagnostic {
        message: error.to_string(),
        span: Some(error.span()),
        stage: Stage::Lowering,
    }]
}

/// Validate MIR leaving lowering for consumers other than the self-validating LLVM backend.
fn validate_lowered_values(module: &MirModule) -> Result<(), Vec<Diagnostic>> {
    for function in &module.functions {
        validation::validate_values(&function.blocks).map_err(|error| {
            vec![Diagnostic {
                message: format!("Invalid MIR in {}: {error}", function.name),
                span: None,
                stage: Stage::Lowering,
            }]
        })?;
    }

    Ok(())
}
