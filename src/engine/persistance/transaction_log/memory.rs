use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;

use crate::engine::{
    persistance::transaction_log::{TransactionLog, TransactionLogError},
    Transaction, TransactionId,
};

/// An in-memory implementation of the `TransactionLog` trait.
/// Stores transactions in a thread-safe `Vec` and provides lookup by ID.
#[derive(Debug, Clone)]
pub struct InMemoryTransactionLog {
    inner: Arc<Mutex<HashMap<TransactionId, Transaction>>>,
}

impl InMemoryTransactionLog {
    /// Creates a new
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryTransactionLog {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl TransactionLog for InMemoryTransactionLog {
    fn append_and_sync(&self, tx: Transaction) -> Result<(), TransactionLogError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|_| TransactionLogError::Unavailable)?;
        lock.insert(tx.id, tx);
        Ok(())
    }

    async fn get_transaction(
        &self,
        id: TransactionId,
    ) -> Result<Option<Transaction>, TransactionLogError> {
        let lock = self
            .inner
            .lock()
            .map_err(|_| TransactionLogError::Unavailable)?;
        Ok(lock.get(&id).cloned())
    }
}
