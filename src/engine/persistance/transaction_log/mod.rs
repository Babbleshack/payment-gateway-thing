use async_trait::async_trait;
use thiserror::Error;

use crate::engine::{Transaction, TransactionId};

pub mod memory;

#[derive(Debug, Error)]
pub enum TransactionLogError {
    /// The transaction log is not accessible due to a system error (e.g., I/O error, poisoned lock)
    #[error("transaction log is not accessible")]
    Unavailable,
    /// The requested transaction ID does not exist in the log
    #[error("transaction not found")]
    TransactionNotFound,
}

/// A transaction log is a `Writa-ahead-log` structure used to record a
/// 'happens-before' relationship between `Transaction` events. The log may be used for recovery in
/// the event of a system failure.
#[async_trait]
pub trait TransactionLog {
    /// Append a `Transaction` event to the WaL
    fn append_and_sync(&self, tx: Transaction) -> Result<(), TransactionLogError>;

    /// Retrieve a `Transaction` by its ID.
    async fn get_transaction(
        &self,
        id: TransactionId,
    ) -> Result<Option<Transaction>, TransactionLogError>;
}
