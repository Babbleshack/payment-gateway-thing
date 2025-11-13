use clap::Parser;
use tracing_subscriber::{EnvFilter, fmt};

use crate::{
    cli::Cli,
    engine::{
        PaymentProcessor,
        loader::filesystem::FileSystemPaymentDataLoader,
        persistance::{
            client::{ClientRepository, ClientRequest, memory::InMemoryClientRepository},
            transaction_log::memory::InMemoryTransactionLog,
        },
    },
};

mod cli;
mod engine;
mod schema;

/// Helper for starting tracing
pub fn setup_observability() {
    fmt::Subscriber::builder()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
}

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
