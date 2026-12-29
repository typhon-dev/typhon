//! Typhon Language Server
//!
//! LSP implementation for the Typhon programming language.

use std::error::Error;

use tower_lsp::{LspService, Server};
use typhon_lsp::server::TyphonLanguageServer;

/// Serves the language server over standard input and output.
///
/// ## Errors
///
/// Currently completes successfully when the transport stops.
#[tokio::main]
#[expect(
    clippy::redundant_pub_crate,
    reason = "The routing-only binary root imports this entry point without exposing it publicly."
)]
pub(crate) async fn main() -> Result<(), Box<dyn Error + Sync + Send>> {
    // Initialize logging
    env_logger::init();

    log::info!("Starting Typhon Language Server");

    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    // Create a new language server instance
    let (service, socket) = LspService::build(TyphonLanguageServer::new).finish();

    // Start the language server
    Server::new(stdin, stdout, socket).serve(service).await;

    Ok(())
}
