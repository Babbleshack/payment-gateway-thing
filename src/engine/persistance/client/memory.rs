use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use crate::engine::{
    persistance::client::{ClientRepository, ClientRespositoryError},
    Client, ClientId, Decimal,
};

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
    async fn query_client(&self, id: ClientId) -> Result<Option<Client>, ClientRespositoryError> {
        let lock = self.inner.lock().expect("lock poisoned");
        Ok(lock.get(&id).cloned())
    }

    async fn upsert_client(&self, client: Client) -> Result<Client, ClientRespositoryError> {
        let mut lock = self.inner.lock().expect("Client repository lock poisoned");
        lock.insert(client.id, client.clone());
        Ok(client)
    }

    /// Retrieves a client by ID, or returns a new zero-balance, unlocked client if not found.
    async fn get_or_create_client(&self, id: ClientId) -> Result<Client, ClientRespositoryError> {
        let lock = self.inner.lock().expect("Mutex poisoned");
        Ok(lock.get(&id).cloned().unwrap_or(Client {
            id,
            available: Decimal::ZERO,
            held: Decimal::ZERO,
            total: Decimal::ZERO,
            locked: false,
        }))
    }
}
