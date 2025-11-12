use std::pin::Pin;

use async_trait::async_trait;
/// Dataloader used to fetch data from upstream sources
use futures::Stream;
use thiserror::Error;

use crate::schema::TransactionDto;

pub mod filesystem;

/// Errors returned by dataloader
#[derive(Debug, Error)]
pub enum DataLoaderError {}

pub type PaymentStream =
    Pin<Box<dyn Stream<Item = Result<TransactionDto, DataLoaderError>> + Send>>;

#[async_trait]
pub trait PaymentDataLoader {
    async fn load_payments(&self) -> PaymentStream;
}
