//! Parse an optional source file, or a deterministic embedded module, and display its AST.

use std::{env, error, fs, io, sync};

use io::Write;
use typhon_ast::nodes::{ASTNode, AnyNode};
use typhon_macros::unused_deps;
use typhon_parser::parser::Parser;
use typhon_source::types::SourceManager;

unused_deps![criterion, insta, rstest, thiserror, typhon_lexer];

type MainResult<T> = Result<T, Box<dyn error::Error>>;

const SOURCE: &str = r"def add(x: int, y: int) -> int:
    return x + y

result = add(40, 2)
";

fn main() -> MainResult<()> {
    let mut args = env::args_os().skip(1);
    let path = args.next();

    if args.next().is_some() {
        return Err(
            io::Error::new(io::ErrorKind::InvalidInput, "usage: parse_module [source.ty]").into()
        );
    }

    let (file_name, source) = match path {
        Some(path) => (path.to_string_lossy().into_owned(), fs::read_to_string(path)?),
        None => ("parse_module.ty".to_string(), SOURCE.to_string()),
    };
    let mut source_manager = SourceManager::new();
    let file_id = source_manager.add_file(file_name, source.clone());
    let mut parser = Parser::new(&source, file_id, sync::Arc::new(source_manager));
    let module_id = parser.parse_module()?;
    let module_node = parser
        .ast()
        .get_node(module_id)
        .ok_or_else(|| io::Error::other("parsed module was not stored in the AST"))?;
    let AnyNode::Module(module) = &module_node.data else {
        return Err(io::Error::other("parsed root node is not a module").into());
    };
    let mut stdout = io::stdout().lock();

    writeln!(stdout, "Parsed module node: {module_id}")?;
    writeln!(stdout, "Top-level statements: {}", module.statements.len())?;
    writeln!(stdout, "AST nodes allocated: {}", parser.ast().node_count())?;
    writeln!(stdout, "\nAST nodes:")?;

    let mut node_ids = Vec::new();
    let _ = parser.ast().traverse_pre_order(module_id, &mut |node_id| {
        node_ids.push(node_id);

        true
    });

    for node_id in node_ids {
        let Some(node) = parser.ast().get_node(node_id) else {
            continue;
        };
        let children = node
            .data
            .children()
            .into_iter()
            .map(|child_id| child_id.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        writeln!(
            stdout,
            "  {node_id}: {} [{:?}] children=[{}] span={}..{}",
            node.data, node.kind, children, node.span.start, node.span.end
        )?;
    }

    if parser.diagnostics().is_empty() {
        writeln!(stdout, "Diagnostics: none")?;
    } else {
        writeln!(stdout, "Diagnostics:\n{}", parser.diagnostics().emit())?;
    }

    Ok(())
}
