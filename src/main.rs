use tokio::process;
use tracing_subscriber::{fmt, EnvFilter};

use crate::engine::{
    loader::filesystem::FileSystemPaymentDataLoader,
    persistance::{
        client::{memory::InMemoryClientRepository, ClientRepository, ClientRequest},
        transaction_log::memory::InMemoryTransactionLog,
    },
    PaymentProcessor,
};

mod engine;
mod schema;

const TRANSACTION_CSV_PATH: &str = "./resources/transactions.csv";

/// Helper for starting tracing
pub fn setup_observability() {
    fmt::Subscriber::builder()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
}

#[tokio::main]
async fn main() -> Result<(), ()> {
    setup_observability();

    // Setup context

    let loader = FileSystemPaymentDataLoader::new(TRANSACTION_CSV_PATH);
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
