//! Typhon Language Server
//!
//! LSP implementation for the Typhon programming language.

mod capabilities;
mod document;
mod handlers;
mod server;
mod utils;

use std::error;

use tower_lsp::{LspService, Server};

#[tokio::main]
async fn main() -> Result<(), Box<dyn error::Error + Sync + Send>> {
    // Initialize logging
    env_logger::init();

    log::info!("Starting Typhon Language Server");

    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    // Create a new language server instance
    let (service, socket) = LspService::build(server::TyphonLanguageServer::new).finish();

    // Start the language server
    Server::new(stdin, stdout, socket).serve(service).await;

    Ok(())
}
