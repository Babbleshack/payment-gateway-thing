/// The payment processing engine, consumes a stream of events and produces a stream of client
/// states
use fastnum::D256;
use futures::{StreamExt, TryStreamExt};
use thiserror::Error;
use tracing::{info, warn};

use crate::engine::{
    loader::{DataLoaderError, PaymentDataLoader},
    persistance::{
        client::ClientRepository,
        transaction_log::{TransactionLog, TransactionLogError},
    },
};

pub mod loader;
pub mod persistance;

/// Represent a positive value
pub type Decimal = D256;

/// A `Client` id type
pub type ClientId = u32;
/// A `Transaction` id type
pub type TransactionId = u16;

/// The type of a `Transaction` record
#[derive(Debug, Clone)]
pub enum TransactionType {
    /// A 'credit' of funds into a client account. A 'deposit' shall increase a clients `available`
    /// and `total` funds.
    Deposit { amount: Decimal },
    /// A `debit` of funds from a client account. A `withdrawal` shall decrease a clients
    /// 'available' and 'total' funds.
    Withdrawal { amount: Decimal },
    /// A 'disputed' transaction. Identifies a `Transaction` by its `TransasctionId`. Funds
    /// represented by the `Transaction` are moved from the clients 'available' into the client `held` funds.
    /// NOTE: assumes valye less than 2'^256!!
    Dispute { transaction: TransactionId },
    /// A 'Resolve' event, resolves a previously disputed transaction. Identifies a `Transaction` by its `TransasctionId`. Funds
    /// represented by the `Transaction` are moved from the client 'held' funds into the client `available` funds.
    /// NOTE: assumes valye less than 2'^256!!
    Resolve { transaction: TransactionId },
}

/// A client of the payment gateway
#[derive(Debug, Clone)]
pub struct Client {
    id: ClientId,
    /// Funds which are 'available'
    available: Decimal,
    held: Decimal,
    total: Decimal,
    locked: bool,
}

/// A `Transaction` represents a purchase of a asset
#[derive(Debug, Clone)]
pub struct Transaction {
    /// ID of this `Transaction`
    id: TransactionId,
    /// ID of client
    client_id: ClientId,
    /// `TransactionType` of this transaction
    r#type: TransactionType,
}

impl Transaction {
    pub fn new(id: TransactionId, client_id: ClientId, r#type: TransactionType) -> Self {
        Self {
            id,
            client_id,
            r#type,
        }
    }
}

#[derive(Debug, Error)]
pub enum PaymentProcessorError {
    #[error("Dataloader error")]
    Dataloading(#[from] DataLoaderError),
    #[error("Error record to TransactionLog")]
    TransactionLog(#[from] TransactionLogError),
}

/// Processes payment events
pub struct PaymentProcessor<L, T, C>
where
    L: PaymentDataLoader,
    T: TransactionLog,
    C: ClientRepository,
{
    loader: L,
    transaction_log: T,
    client_repository: C,
}

impl<L, T, C> PaymentProcessor<L, T, C>
where
    L: PaymentDataLoader,
    T: TransactionLog,
    C: ClientRepository,
{
    pub fn new(loader: L, transaction_log: T, client_repository: C) -> Self {
        Self {
            loader,
            transaction_log,
            client_repository,
        }
    }

    pub async fn process_transactions(&self) -> Result<(), PaymentProcessorError> {
        info!("Processing transactions");
        self.loader
            .load_payments()
            .await?
            .for_each(async |transaction_res| {
                match transaction_res {
                    Ok(transaction) => {
                        // Append to log
                        self.transaction_log.append_and_sync(transaction.clone());
                        self.process_transaction(transaction).await.unwrap();
                    }
                    Err(err) => warn!("error processing transaction: {err:?}"),
                }
            });

        Ok(())
    }

    async fn process_transaction(
        &self,
        transaction: Transaction,
    ) -> Result<(), PaymentProcessorError> {
        todo!()
    }
}

#[cfg(test)]
mod tests {

    const SAMPLE_DATA: &str = r"
    type, client, tx, amount
    deposit, 1, 1, 1.0
    deposit, 2, 2, 2.0
    deposit, 1, 3, 2.0
    withdrawal, 1, 4, 1.5
    withdrawal, 2, 5, 3.0
";
}
