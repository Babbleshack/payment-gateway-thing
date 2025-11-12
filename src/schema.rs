use fastnum::decimal::ParseError;
use serde::Deserialize;
use thiserror::Error;

use crate::engine::{ClientId, Transaction, TransactionId, TransactionType};

/// Transaction Parsing errors
#[derive(Debug, Error)]
pub enum TransactionParseError {
    #[error("Unknown TransactionType: {0}")]
    UnknownType(String),
    #[error("Missing amount for transaction type: {0}")]
    MissingAmount(String),
    #[error("Invalid amount format: {amount_string}: error: {source}")]
    InvalidAmount {
        amount_string: String,
        #[source]
        source: ParseError,
    },
}

/// Schemas of DTO types

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionDto {
    #[serde(rename = "type")]
    type_str: String,
    client: ClientId,
    tx: TransactionId,
    amount: Option<String>,
}

impl TryFrom<&TransactionDto> for Transaction {
    type Error = TransactionParseError;

    fn try_from(value: &TransactionDto) -> Result<Self, Self::Error> {
        //TODO: chargeback
        let transaction_type = match value.type_str.as_str() {
            "deposit" => {
                let amount_str = value
                    .amount
                    .as_ref()
                    .ok_or_else(|| TransactionParseError::MissingAmount("deposit".into()))?;
                let amount =
                    amount_str
                        .parse()
                        .map_err(|source| TransactionParseError::InvalidAmount {
                            amount_string: "deposit".to_string(),
                            source,
                        })?;
                TransactionType::Deposit { amount }
            }
            "withdrawal" => {
                let amount_string = value
                    .amount
                    .as_ref()
                    .ok_or_else(|| TransactionParseError::MissingAmount("withdrawal".into()))?;
                let amount = amount_string.parse().map_err(|source| {
                    TransactionParseError::InvalidAmount {
                        amount_string: amount_string.clone(),
                        source,
                    }
                })?;
                TransactionType::Withdrawal { amount }
            }
            "dispute" => TransactionType::Dispute {
                transaction: value.tx,
            },
            "resolve" => TransactionType::Resolve {
                transaction: value.tx,
            },
            _ => return Err(TransactionParseError::UnknownType(value.type_str.clone())),
        };

        Ok(Self::new(value.tx, value.client, transaction_type))
    }
}
