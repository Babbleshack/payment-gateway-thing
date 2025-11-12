use async_trait::async_trait;

use crate::engine::persistance::transaction_log::TransactionLog;

pub struct InMemoryTransactionLog;

impl TransactionLog for InMemoryTransactionLog {
    fn append_and_sync(
        &self,
        tx: crate::schema::TransactionDto,
    ) -> Result<(), super::TransactionLogError> {
        todo!()
    }
}
