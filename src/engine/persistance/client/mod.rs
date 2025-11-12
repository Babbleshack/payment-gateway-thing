use async_trait::async_trait;
use thiserror::Error;

use crate::engine::{Client, ClientId};

pub mod memory;

#[derive(Debug, Error)]
pub enum ClientRespositoryError {}

#[async_trait]
pub trait ClientRepository {
    async fn query_client(&self, id: ClientId) -> Result<Option<Client>, ClientRespositoryError>;
    async fn upsert_client(&self, client: Client) -> Result<Client, ClientRespositoryError>;
    /// Retrieves a client by ID, or returns a new zero-balance, unlocked client if not found.
    async fn get_or_create_client(&self, id: ClientId) -> Result<Client, ClientRespositoryError>;
}
