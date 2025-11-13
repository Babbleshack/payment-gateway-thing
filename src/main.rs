
use clap::Parser;

use crate::{
    cli::Cli,
    engine::{
        loader::filesystem::FileSystemPaymentDataLoader,
        persistance::{
            client::{memory::InMemoryClientRepository, ClientRepository, ClientRequest},
            transaction_log::memory::InMemoryTransactionLog,
        },
        PaymentProcessor,
    },
    util::setup_observability,
};

mod cli;
mod engine;
mod schema;
mod util;

#[tokio::main]
async fn main() -> Result<(), ()> {
    setup_observability();

    let cli = Cli::parse();

    // Setup context

    let loader = FileSystemPaymentDataLoader::new(cli.input);
    let transaction_log = InMemoryTransactionLog::default();
    let client_persistance = InMemoryClientRepository::new();

    let engine = PaymentProcessor::new(loader, transaction_log, client_persistance.clone());

    // TODO:setup cancellation token and handle graceful shutdown

    if let Err(e) = engine.process_transactions().await {
        eprintln!("Error: {e}");
        return Ok(());
    }

    let clients = match client_persistance.query_clients(ClientRequest).await {
        Ok(clients) => clients,
        Err(e) => {
            eprintln!("Failed to retrieve client states: {e}");
            return Ok(());
        }
    };

    println!("client,available,held,total,locked");
    for client in clients {
        println!(
            "{},{:.4},{:.4},{:.4},{}",
            client.id, client.available, client.held, client.total, client.locked
        );
    }

    Ok(())
}
