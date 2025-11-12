use std::pin::Pin;

use async_trait::async_trait;
/// Dataloader used to fetch data from upstream sources
use futures::Stream;
use thiserror::Error;

use crate::{engine::Transaction, schema::TransactionParseError};

pub mod filesystem;

/// Errors that can occur when loading payment data from a source.
#[derive(Debug, Error)]
pub enum DataLoaderError {
    /// An I/O error occurred (e.g, file not found, permission denied).
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// An error whilst parsing csv row
    #[error("CSV error: {0}")]
    Csv(#[from] csv_async::Error),

    #[error("Parsing transaction error")]
    Parsing(#[from] TransactionParseError),
}

pub type PaymentStream = Pin<Box<dyn Stream<Item = Result<Transaction, DataLoaderError>> + Send>>;

#[async_trait]
pub trait PaymentDataLoader {
    async fn load_payments(&self) -> Result<PaymentStream, DataLoaderError>;
}
