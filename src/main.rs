use fastnum::{dec256, D256};
use uuid::Uuid;

/// Represent a positive value
type Decimal = D256;

/// A `Client` id type
type ClientId = u32;
/// A `Transaction` id type
type TransactionId = u16;

/// The type of a `Transaction` record
#[derive(Debug)]
enum TransactionType {
    /// A 'credit' of funds into a client account. A 'deposit' shall increase a clients `available`
    /// and `total` funds.
    Deposit { amount: Decimal },
    /// A `debit` of funds from a client account. A `withdrawal` shall decrease a clients
    /// 'available' and 'total' funds.
    Withdrawal { amount: Decimal },
    /// A 'disputed' transaction. Identifies a `Transaction` by its `TransasctionId`. Funds
    /// represented by the `Transaction` are moved from the clients 'available' into the client `held` funds.
    Dispute { transaction: TransactionId },
    /// A 'Resolve' event, resolves a previously disputed transaction. Identifies a `Transaction` by its `TransasctionId`. Funds
    /// represented by the `Transaction` are moved from the client 'held' funds into the client `available` funds.
    Resolve { transaction: TransactionId },
}

/// A client of the payment gateway
#[derive(Debug)]
struct Client {
    /// Funds which are 'available'
    available: Decimal,
    held: Decimal,
    locked: bool,
}

/// A `Transaction` represents a purchase of a asset
#[derive(Debug)]
struct Transaction {
    /// ID of this `Transaction`
    id: ClientId,
    /// ID of client
    client_id: TransactionId,

    /// `TransactionType` of this transaction
    r#type: TransactionType,

    /// Volume transfered during this 'movement'
    /// NOTE: assumes valye less than 2'^256!!
    amount: Decimal,
}

fn main() {
    println!("Hello, world!");
}
