/// The payment processing engine, consumes a stream of events and produces a stream of client
/// states
use fastnum::UD256;
use futures::TryStreamExt;
use thiserror::Error;
use tracing::{debug, info, trace};

use crate::engine::{
    loader::{DataLoaderError, PaymentDataLoader},
    persistance::{
        client::{ClientRepository, ClientRespositoryError},
        transaction_log::{TransactionLog, TransactionLogError},
    },
};

pub mod loader;
pub mod persistance;

/// Represent a positive value
pub type UnsignedDecimal = UD256;

/// A `Client` id type
pub type ClientId = u32;
/// A `Transaction` id type
pub type TransactionId = u16;

/// The type of a `Transaction` record
#[derive(Debug, Clone)]
pub enum TransactionType {
    /// A 'credit' of funds into a client account. A 'deposit' shall increase a clients `available`
    /// and `total` funds.
    Deposit { amount: UnsignedDecimal },
    /// A `debit` of funds from a client account. A `withdrawal` shall decrease a clients
    /// 'available' and 'total' funds.
    Withdrawal { amount: UnsignedDecimal },
    /// A 'disputed' transaction. Identifies a `Transaction` by its `TransasctionId`. Funds
    /// represented by the `Transaction` are moved from the clients 'available' into the client `held` funds.
    /// NOTE: assumes valye less than 2'^256!!
    Dispute { transaction: TransactionId },
    /// A 'Resolve' event, resolves a previously disputed transaction. Identifies a `Transaction` by its `TransasctionId`. Funds
    /// represented by the `Transaction` are moved from the client 'held' funds into the client `available` funds.
    /// NOTE: assumes valye less than 2'^256!!
    Resolve { transaction: TransactionId },
    /// A 'Chargeback' event, finalizes a dispute in favor of the client. Identifies a `Transaction` by its `TransasctionId`.
    /// The funds represented by the `Transaction` are removed from the client's `held` and `total` funds, and the client account is **locked**.
    /// NOTE: assumes value less than 2'^256!!
    #[allow(dead_code)]
    Chargeback { transaction: TransactionId },
}

/// A client of the payment gateway
#[derive(Debug, Clone)]
pub struct Client {
    pub id: ClientId,
    /// Funds which are 'available'
    pub available: UnsignedDecimal,
    pub held: UnsignedDecimal,
    pub total: UnsignedDecimal,
    pub locked: bool,
}

/// A `Transaction` represents a purchase of a asset
#[derive(Debug, Clone)]
pub struct Transaction {
    /// ID of this `Transaction`
    pub(crate) id: TransactionId,
    /// ID of client
    pub(crate) client_id: ClientId,
    /// `TransactionType` of this transaction
    pub(crate) r#type: TransactionType,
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
    #[error("Client repository")]
    ClientRepository(#[from] ClientRespositoryError),
}

/// Process a transaction by updating the client's account state according to the `TransactionType`.
/// This function processes a single transaction and applies the corresponding operation used to
/// derive a new client 'state'.
/// - The `client_repository` is used to load the current client state (creating a new one if necessary)
///   and to save the updated state after processing.
/// - The `transaction_log` is used to look up the original transaction during dispute, resolve, and
///   chargeback events to determine the amount involved.
///
/// The function implements the following logic:
/// - Deposit: Increases both the clients `available` and `total` funds.
/// - Withdrawal: Decreases clients `available` and `total` funds. Skips transaction if the client has insufficient funds.
/// - Dispute: Looks up the original transaction. If found and it belongs to the client, moves the
///   transaction amount from `available` to `held` funds.
/// - Resolve: Reverses a dispute by moving the amount from `held` back to `available`.
/// - Chargeback: finalisses a dispute by removing the amount from `held` and `total` funds
///   and locking the client's account.
///
/// If a clients account is locked, new deposits and withdrawals are ignored.
async fn process_transaction<ClientPersistance, WaL>(
    transaction: Transaction,
    client_repository: ClientPersistance,
    transaction_log: WaL,
) -> Result<(), PaymentProcessorError>
where
    ClientPersistance: ClientRepository,
    WaL: TransactionLog,
{
    debug!(?transaction, "processing transaction");
    let mut client = client_repository
        .get_or_create_client(transaction.client_id)
        .await?;

    // skip deposits and withdrawals for locked clients
    if client.locked
        && matches!(
            transaction.r#type,
            TransactionType::Deposit { .. } | TransactionType::Withdrawal { .. }
        )
    {
        return Ok(());
    }

    match transaction.r#type {
        TransactionType::Deposit { amount } => {
            client.available += amount;
            client.total += amount;
        }
        TransactionType::Withdrawal { amount } => {
            if client.available < amount {
                // skip due to insufficient funds
                // TODO: consider if we should return an error here and report it?
                return Ok(());
            }
            client.available -= amount;
            client.total -= amount;
        }
        TransactionType::Dispute {
            transaction: disputed_tx_id,
        } => {
            if let Some(tx) = transaction_log.get_transaction(disputed_tx_id).await?
                && tx.client_id == transaction.client_id
            {
                let amount = match tx.r#type {
                    TransactionType::Deposit { amount }
                    | TransactionType::Withdrawal { amount } => amount,
                    _ => return Ok(()),
                };

                if client.available >= amount {
                    client.available -= amount;
                    client.held += amount;
                }
            }
        }
        TransactionType::Resolve {
            transaction: resolved_tx_id,
        } => {
            if let Some(tx) = transaction_log.get_transaction(resolved_tx_id).await?
                && tx.client_id == transaction.client_id
            {
                let amount = match tx.r#type {
                    TransactionType::Deposit { amount }
                    | TransactionType::Withdrawal { amount } => amount,
                    _ => return Ok(()),
                };

                if client.held >= amount {
                    client.held -= amount;
                    client.available += amount;
                }
            }
        }
        TransactionType::Chargeback {
            transaction: charged_back_tx_id,
        } => {
            if let Some(tx) = transaction_log.get_transaction(charged_back_tx_id).await?
                && tx.client_id == transaction.client_id
            {
                let amount = match tx.r#type {
                    TransactionType::Deposit { amount }
                    | TransactionType::Withdrawal { amount } => amount,
                    _ => return Ok(()),
                };

                trace!(?transaction, %amount, "Doing chargeback: client: {client:#?}");

                if client.held >= amount {
                    client.held -= amount;
                    client.total -= amount;
                    client.locked = true;
                }
            }
        }
    }

    client_repository.upsert_client(client).await?;

    Ok(())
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
    L: PaymentDataLoader + Clone,
    T: TransactionLog + Clone,
    C: ClientRepository + Clone,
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
        let transaction_stream = self.loader.load_payments().await?;

        transaction_stream
            .map_err(PaymentProcessorError::Dataloading)
            .try_for_each(|transaction| async move {
                self.transaction_log
                    .append_and_sync(transaction.clone())
                    .map_err(PaymentProcessorError::TransactionLog)?;
                process_transaction(
                    transaction,
                    self.client_repository.clone(),
                    self.transaction_log.clone(),
                )
                .await?;
                Ok(())
            })
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use fastnum::UD256;

    use crate::engine::persistance::client::ClientRepository;
    use crate::engine::persistance::transaction_log::TransactionLog;
    use crate::engine::process_transaction;
    use crate::util::setup_testing_logs;

    use crate::engine::{
        Client, Transaction, TransactionType, UnsignedDecimal,
        persistance::{
            client::memory::InMemoryClientRepository,
            transaction_log::memory::InMemoryTransactionLog,
        },
    };

    fn dec(n: u64) -> UnsignedDecimal {
        UD256::from(n)
    }

    struct ProcessTransactionTestCase {
        name: &'static str,
        initial_client: Option<Client>,
        initial_transactions: Vec<Transaction>,
        transaction_to_process: Transaction,
        expected_client: Client,
    }

    #[tokio::test]
    async fn test_process_transactions() {
        setup_testing_logs();
        let test_table = vec![
            ProcessTransactionTestCase {
                name: "deposit increases available and total",
                initial_client: None,
                initial_transactions: vec![],
                transaction_to_process: Transaction::new(
                    1,
                    1,
                    TransactionType::Deposit { amount: dec(2) },
                ),
                expected_client: Client {
                    id: 1,
                    available: dec(2),
                    held: dec(0),
                    total: dec(2),
                    locked: false,
                },
            },
            ProcessTransactionTestCase {
                name: "withdrawal with sufficient funds decreases available and total",
                initial_client: Some(Client {
                    id: 1,
                    available: dec(5),
                    held: dec(0),
                    total: dec(5),
                    locked: false,
                }),
                initial_transactions: vec![],
                transaction_to_process: Transaction::new(
                    2,
                    1,
                    TransactionType::Withdrawal { amount: dec(3) },
                ),
                expected_client: Client {
                    id: 1,
                    available: dec(2),
                    held: dec(0),
                    total: dec(2),
                    locked: false,
                },
            },
            ProcessTransactionTestCase {
                name: "withdrawal with insufficient funds is skipped",
                initial_client: Some(Client {
                    id: 1,
                    available: dec(1),
                    held: dec(0),
                    total: dec(1),
                    locked: false,
                }),
                initial_transactions: vec![],
                transaction_to_process: Transaction::new(
                    3,
                    1,
                    TransactionType::Withdrawal { amount: dec(5) },
                ),
                expected_client: Client {
                    id: 1,
                    available: dec(1),
                    held: dec(0),
                    total: dec(1),
                    locked: false,
                },
            },
            ProcessTransactionTestCase {
                name: "dispute moves funds from available to held",
                initial_client: Some(Client {
                    id: 1,
                    available: dec(10),
                    held: dec(0),
                    total: dec(10),
                    locked: false,
                }),
                initial_transactions: vec![Transaction::new(
                    10,
                    1,
                    TransactionType::Deposit { amount: dec(5) },
                )],
                transaction_to_process: Transaction::new(
                    11,
                    1,
                    TransactionType::Dispute { transaction: 10 },
                ),
                expected_client: Client {
                    id: 1,
                    available: dec(5),
                    held: dec(5),
                    total: dec(10),
                    locked: false,
                },
            },
            ProcessTransactionTestCase {
                name: "resolve moves funds from held to available",
                initial_client: Some(Client {
                    id: 1,
                    available: dec(5),
                    held: dec(5),
                    total: dec(10),
                    locked: false,
                }),
                initial_transactions: vec![Transaction::new(
                    10,
                    1,
                    TransactionType::Deposit { amount: dec(5) },
                )],
                transaction_to_process: Transaction::new(
                    12,
                    1,
                    TransactionType::Resolve { transaction: 10 },
                ),
                expected_client: Client {
                    id: 1,
                    available: dec(10),
                    held: dec(0),
                    total: dec(10),
                    locked: false,
                },
            },
            ProcessTransactionTestCase {
                name: "chargeback decreases held and total funds, account is locked",
                initial_client: Some(Client {
                    id: 1,
                    available: dec(5),
                    held: dec(5),
                    total: dec(10),
                    locked: false,
                }),
                initial_transactions: vec![Transaction::new(
                    10,
                    1,
                    TransactionType::Deposit { amount: dec(5) },
                )],
                transaction_to_process: Transaction::new(
                    13,
                    1,
                    TransactionType::Chargeback { transaction: 10 },
                ),
                expected_client: Client {
                    id: 1,
                    available: dec(5),
                    held: dec(0),
                    total: dec(5),
                    locked: true,
                },
            },
        ];

        // Do tests

        for test in test_table {
            let client_repo = InMemoryClientRepository::new();
            if let Some(c) = &test.initial_client {
                client_repo
                    .upsert_client(c.clone())
                    .await
                    .expect("upsert client");
            }

            let tx_log = InMemoryTransactionLog::new();
            for tx in &test.initial_transactions {
                tx_log.append_and_sync(tx.clone()).expect("seed tx log");
            }

            let res = process_transaction(
                test.transaction_to_process.clone(),
                client_repo.clone(),
                tx_log.clone(),
            )
            .await;

            assert!(
                res.is_ok(),
                "{}: process_transaction returned error: {:?}",
                test.name,
                res
            );

            let stored_client = client_repo
                .get_or_create_client(test.expected_client.id)
                .await
                .expect("did not find client");

            assert_eq!(
                stored_client.available, test.expected_client.available,
                "{}: available mismatch",
                test.name
            );
            assert_eq!(
                stored_client.held, test.expected_client.held,
                "{}: held mismatch",
                test.name
            );
            assert_eq!(
                stored_client.total, test.expected_client.total,
                "{}: total mismatch",
                test.name
            );
            assert_eq!(
                stored_client.locked, test.expected_client.locked,
                "{}: locked mismatch",
                test.name
            );
        }
    }
}
