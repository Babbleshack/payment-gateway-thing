use async_trait::async_trait;

use crate::engine::loader::PaymentDataLoader;

pub struct FilesystemPaymentDataLoader;

#[async_trait]
impl PaymentDataLoader for FilesystemPaymentDataLoader {
    async fn load_payments(&self) -> super::PaymentStream {
        todo!()
    }
}
