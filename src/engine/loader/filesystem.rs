use std::path::Path;

use async_trait::async_trait;
use csv_async::AsyncReaderBuilder;
use futures::StreamExt;
use futures::TryFutureExt;
use futures::TryStreamExt;
use tokio::{fs::File, io::BufReader};

use crate::{
    engine::{
        loader::{DataLoaderError, PaymentDataLoader},
        Transaction,
    },
    schema::TransactionDto,
};

pub struct FileSystemPaymentDataLoader<P> {
    path: P,
}

#[allow(dead_code)]
impl<P> FileSystemPaymentDataLoader<P>
where
    P: AsRef<Path>,
{
    pub fn new(path: P) -> Self {
        Self { path }
    }
}

#[async_trait]
impl<P> PaymentDataLoader for FileSystemPaymentDataLoader<P>
where
    P: AsRef<Path> + Send + Sync + Clone,
{
    async fn load_payments(&self) -> Result<super::PaymentStream, DataLoaderError> {
        let file = File::open(self.path.clone())
            .await
            .map_err(DataLoaderError::Io)?;

        let reader = BufReader::new(file);
        let csv_reader = AsyncReaderBuilder::new().create_deserializer(reader);

        Ok(Box::pin(
            csv_reader
                .into_deserialize::<TransactionDto>()
                .map(
                    move |parse_transaction_dto_res| match parse_transaction_dto_res {
                        Ok(ref dto) => {
                            Ok(Transaction::try_from(dto).map_err(DataLoaderError::Parsing)?)
                        }
                        Err(err) => Err(DataLoaderError::Csv(err)),
                    },
                ),
        ))
    }
}
