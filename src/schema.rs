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
    #[error("Invalid amount format: {amount_string}")]
    InvalidAmount { amount_string: String },
    #[error("Client id was invalid: {0}")]
    InvalidClientId(String),
    #[error("Transaction id was invalid: {0}")]
    InvalidTransactionId(String),
}

/// Schemas of DTO types

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionDto {
    #[serde(rename = "type")]
    #[serde(alias = " type")]
    #[serde(alias = " type ")]
    #[serde(alias = "type ")]
    type_str: String,
    #[serde(alias = " client")]
    #[serde(alias = " client ")]
    #[serde(alias = "client ")]
    client: String,
    #[serde(alias = " tx")]
    #[serde(alias = " tx ")]
    #[serde(alias = "tx ")]
    tx: String,
    #[serde(alias = " amount")]
    #[serde(alias = " amount ")]
    #[serde(alias = "amount ")]
    amount: Option<String>,
}

impl TryFrom<&TransactionDto> for Transaction {
    type Error = TransactionParseError;

    fn try_from(tx_dto: &TransactionDto) -> Result<Self, Self::Error> {
        let client_id: ClientId = tx_dto
            .client
            .trim()
            .parse()
            .map_err(|_| TransactionParseError::InvalidClientId(tx_dto.client.clone()))?;

        let transaction_id: TransactionId = tx_dto
            .tx
            .trim()
            .parse()
            .map_err(|_| TransactionParseError::InvalidTransactionId(tx_dto.tx.clone()))?;

        let tx_type_str = tx_dto.type_str.trim();
        let amount_str_opt = tx_dto.amount.as_ref().map(|amount_str| amount_str.trim());

        let transaction_type = match tx_type_str {
            "deposit" => {
                let amount_str = amount_str_opt
                    .ok_or_else(|| TransactionParseError::MissingAmount("deposit".into()))?;
                let amount =
                    amount_str
                        .parse()
                        .map_err(|_| TransactionParseError::InvalidAmount {
                            amount_string: amount_str.to_string(),
                        })?;
                TransactionType::Deposit { amount }
            }
            "withdrawal" => {
                let amount_string = amount_str_opt
                    .ok_or_else(|| TransactionParseError::MissingAmount("withdrawal".into()))?;
                let amount =
                    amount_string
                        .parse()
                        .map_err(|_| TransactionParseError::InvalidAmount {
                            amount_string: amount_string.to_string(),
                        })?;
                TransactionType::Withdrawal { amount }
            }
            "dispute" => TransactionType::Dispute {
                transaction: transaction_id,
            },
            "resolve" => TransactionType::Resolve {
                transaction: transaction_id,
            },
            _ => return Err(TransactionParseError::UnknownType(tx_dto.type_str.clone())),
        };

        Ok(Self::new(transaction_id, client_id, transaction_type))
    }
}

#[cfg(test)]
mod tests {
    use crate::setup_observability;

    use super::*;
    use fastnum::udec256;

    #[test]
    fn test_transaction_dto_try_from_with_whitespace() {
        setup_observability();
        let dto = TransactionDto {
            type_str: " deposit ".to_string(),
            client: "1".to_string(),
            tx: "1".to_string(),
            amount: Some(" 2.5 ".to_string()),
        };

        let result = Transaction::try_from(&dto);

        assert!(
            result.is_ok(),
            "Got unexpected error from TeyFrom: {:#?}",
            result.err()
        );
        let transaction = result.unwrap();
        if let TransactionType::Deposit { amount } = transaction.r#type {
            assert_eq!(amount, udec256!(2.5));
        } else {
            panic!("Expected Deposit transaction");
        }
        assert_eq!(transaction.id, 1);
        assert_eq!(transaction.client_id, 1);
    }
}
