use async_trait::async_trait;

use crate::engine::{
    persistance::client::{ClientRepository, ClientRespositoryError},
    Client, ClientId,
};

pub struct InMemoryClientRepository;

#[async_trait]
impl ClientRepository for InMemoryClientRepository {
    async fn query_client(&self, id: ClientId) -> Result<Client, ClientRespositoryError> {
        todo!()
    }

    async fn upsert_client(&self, client: Client) -> Result<Client, ClientRespositoryError> {
        todo!()
    }
}
