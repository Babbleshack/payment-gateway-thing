use thiserror::Error;

use crate::schema::TransactionDto;

pub mod memory;

#[derive(Debug, Error)]
pub enum TransactionLogError {}

/// A transaction log is a `Writa-ahead-log` structure used to record a
/// 'happens-before' relationship between `Transaction` events. The log may be used for recovery in
/// the event of a system failure.
pub trait TransactionLog {
    /// Append a `TransactionDto` event to the WaL
    fn append_and_sync(&self, tx: TransactionDto) -> Result<(), TransactionLogError>;
}
