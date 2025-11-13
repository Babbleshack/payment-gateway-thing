use tracing::info;
use tracing_subscriber::{fmt, EnvFilter};

use crate::engine::{
    loader::filesystem::FileSystemPaymentDataLoader,
    persistance::{
        client::memory::InMemoryClientRepository, transaction_log::memory::InMemoryTransactionLog,
    },
    PaymentProcessor,
};

mod engine;
mod schema;

const TRANSACTION_CSV_PATH: &str = "transactions.csv";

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

    let engine = PaymentProcessor::new(loader, transaction_log, client_persistance);

    // TODO:setup cancellation token and handle graceful shutdown

    engine.process_transactions().await.unwrap();

    info!("Hello, world!");
}
