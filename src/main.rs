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
async fn main() {
    setup_observability();

    // Setup context

    let loader = FileSystemPaymentDataLoader::new(TRANSACTION_CSV_PATH);
    let transaction_log = InMemoryTransactionLog::default();
    let client_persistance = InMemoryClientRepository::new();

    let engine = PaymentProcessor::new(loader, transaction_log, client_persistance.clone());

    // TODO:setup cancellation token and handle graceful shutdown

    engine.process_transactions().await.unwrap();

    let clients = client_persistance
        .query_clients(ClientRequest)
        .await
        .expect("Failed to query clients");

    println!("client,available,held,total,locked");

    for client in clients {
        println!(
            "{},{},{},{},{}",
            client.id, client.available, client.held, client.total, client.locked
        );
    }
}
