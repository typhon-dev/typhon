//! Lower a typed module's supported class and function declarations to MIR.

use std::{error, io, sync};

use io::Write;
use typhon_ast::node::AnyNode;
use typhon_macros::unused_deps;
use typhon_mir_builder::context::LoweringContext;
use typhon_parser::parser::Parser;
use typhon_source::types::SourceManager;

unused_deps![
    anyhow,
    clap,
    env_logger,
    log,
    typhon_analyzer,
    typhon_compiler,
    typhon_repl,
    typhon_runtime,
    unicode_width,
    walkdir,
];

const SOURCE: &str = r"class Example:
    def public(self: Example, value: int) -> int:
        return value + 1

    def _private(self: Example, value: int) -> int:
        return value - 1

    def __mangled(self: Example, value: int) -> int:
        return value * 2

def add(x: int, y: int) -> int:
    return x + y

def answer() -> int:
    return add(40, 2)
";

type MainResult<T> = Result<T, Box<dyn error::Error>>;

fn main() -> MainResult<()> {
    let mut source_manager = SourceManager::new();
    let file_id = source_manager.add_file("lower_module.ty".to_string(), SOURCE.to_string());
    let mut parser = Parser::new(SOURCE, file_id, sync::Arc::new(source_manager));
    let module_id = parser.parse_module()?;
    let mut context = LoweringContext::new(parser.ast(), "example_module".to_string());
    let module_node = parser
        .ast()
        .get_node(module_id)
        .ok_or_else(|| io::Error::other("parsed module was not stored in the AST"))?;
    let AnyNode::Module(module) = &module_node.data else {
        return Err(io::Error::other("parsed root node is not a module").into());
    };

    for statement_id in &module.statements {
        let Some(statement_node) = parser.ast().get_node(*statement_id) else {
            continue;
        };

        match &statement_node.data {
            AnyNode::ClassDecl(_) => {
                context.lower_class(*statement_id)?;
            }
            AnyNode::FunctionDecl(_) => {
                context.lower_function(*statement_id)?;
            }
            _ => {}
        }
    }

    let mir_module = context.build();
    let mut stdout = io::stdout().lock();

    writeln!(
        stdout,
        "Lowered {} function(s) and {} type(s) to MIR",
        mir_module.functions.len(),
        mir_module.types.len()
    )?;

    writeln!(stdout, "\n{mir_module}")?;

    Ok(())
}
