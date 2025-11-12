use tracing::info;
use tracing_subscriber::{fmt, EnvFilter};

use crate::engine::{
    loader::filesystem::FilesystemPaymentDataLoader,
    persistance::{
        client::memory::InMemoryClientRepository, transaction_log::memory::InMemoryTransactionLog,
    },
    PaymentProcessor,
};

mod engine;
mod schema;

/// Helper for starting tracing
fn setup_observability() {
    fmt::Subscriber::builder()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
}

#[tokio::main]
async fn main() {
    setup_observability();

    // Setup context

    let loader = FilesystemPaymentDataLoader;
    let transaction_log = InMemoryTransactionLog;
    let client_persistance = InMemoryClientRepository;

    let engine = PaymentProcessor::new(loader, transaction_log, client_persistance);

    // TODO:setup cancellation token and handle graceful shutdown

    engine.process_transactions().await.unwrap();

    info!("Hello, world!");
}
