use async_trait::async_trait;
use thiserror::Error;

use crate::engine::{Client, ClientId};

pub mod memory;

#[derive(Debug, Error)]
pub enum ClientRespositoryError {
    /// Client persistance was unavailable
    #[error("Client persistance was unavailable")]
    Unavailable,
}

/// A newtype for managing request options
#[allow(dead_code)]
pub struct ClientRequest;

#[async_trait]
pub trait ClientRepository {
    async fn upsert_client(&self, client: Client) -> Result<Client, ClientRespositoryError>;
    /// Retrieves a client by ID, or returns a new zero-balance, unlocked client if not found.
    async fn get_or_create_client(&self, id: ClientId) -> Result<Client, ClientRespositoryError>;

    /// Returns a set of clients matching request filters
    async fn query_clients(
        &self,
        _request: ClientRequest,
    ) -> Result<Vec<Client>, ClientRespositoryError>;
}
