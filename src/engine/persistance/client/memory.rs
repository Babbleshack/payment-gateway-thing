use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use crate::engine::persistance::client::ClientRequest;
use crate::engine::{
    Client, ClientId, UnsignedDecimal,
    persistance::client::{ClientRepository, ClientRespositoryError},
};

#[derive(Debug, Clone)]
pub struct InMemoryClientRepository {
    inner: Arc<Mutex<HashMap<ClientId, Client>>>,
}
impl InMemoryClientRepository {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryClientRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ClientRepository for InMemoryClientRepository {
    async fn upsert_client(&self, client: Client) -> Result<Client, ClientRespositoryError> {
        let mut lock = self
            .inner
            .lock()
            .map_err(|_| ClientRespositoryError::Unavailable)?;
        lock.insert(client.id, client.clone());
        Ok(client)
    }

    /// Retrieves a client by ID, or returns a new zero-balance, unlocked client if not found.
    async fn get_or_create_client(&self, id: ClientId) -> Result<Client, ClientRespositoryError> {
        let lock = self
            .inner
            .lock()
            .map_err(|_| ClientRespositoryError::Unavailable)?;
        Ok(lock.get(&id).cloned().unwrap_or(Client {
            id,
            available: UnsignedDecimal::ZERO,
            held: UnsignedDecimal::ZERO,
            total: UnsignedDecimal::ZERO,
            locked: false,
        }))
    }

    async fn query_clients(
        &self,
        _request: ClientRequest,
    ) -> Result<Vec<Client>, ClientRespositoryError> {
        let lock = self
            .inner
            .lock()
            .map_err(|_| ClientRespositoryError::Unavailable)?;
        Ok(lock.values().cloned().collect())
    }
}
