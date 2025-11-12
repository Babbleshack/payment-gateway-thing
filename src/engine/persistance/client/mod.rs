use async_trait::async_trait;
use thiserror::Error;

use crate::engine::{Client, ClientId};

pub mod memory;

#[derive(Debug, Error)]
pub enum ClientRespositoryError {}

#[async_trait]
pub trait ClientRepository {
    async fn query_client(&self, id: ClientId) -> Result<Client, ClientRespositoryError>;
    async fn upsert_client(&self, client: Client) -> Result<Client, ClientRespositoryError>;
}
