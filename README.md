# Payment processor thingy

This applicaiton process payments from a csv and outpus a csv to stdout.

## Usage

The application reads transaction data from a CSV file and outputs the final client account states to stdout in CSV format

Run the application with:

```bash
cargo run -- transactions.csv > accounts.csv
```

### Input CSV

The input file should have the following columns:

- `type`: The transaction type (`deposit`, `withdrawal`, `dispute`, `resolve`, `chargeback`).
- `client`: The client ID.
- `tx`: The transaction ID.
- `amount`: The transaction amount (required for `deposit` and `withdrawal`).

### Output CSV

The outputs includes the final state of all clients with these columns:

- `client`: The client ID.
- `available`: The total funds available
- `held`: The total funds held for disputes
- `total`: The sum of `available` and `held` funds
- `locked`: `true` if the account is locked (e.g., due to a chargeback), `false` otherwise.

All monetary values are formatted with exactly 4 decimal places.

## High level design

A `PaymentProcessor` is responsible for consuming `Transaction` events and calculating client balances.

### PaymentProcesor

The main drive of the application, contains busiess logic and orchestrates other components

### PaymentDataLoader

A _dataloader_ abstraction returns a stream of `Transaction` objects.

### ClientRepository

The `ClientRepository` trait implements abstractions for managing client CRUD operations.

The current version of the project uses a `InMemoryClientRegistrty`. Client states are managed as a in-memory HashMap.

A production deployment might use a relational database such as postgres, mysql, etc.

### TransactionLog

A Write-ahead Log (WAL) abstraction used to store all incoming transactions.
The `PaymentProcessor` relies on this to look up the original transaction during `dispute`, `resolve`, and `chargeback` events.
The current `InMemoryTransactionLog` uses a `HashMap`. A production version might use a persistent file or a message queue like Kafka.

### Error Handling

- The application handles common errors like file I/O issues and CSV parsing failures by logging to stderr.
- Invalid operations (e.g., withdrawal with insufficient funds, dispute of a non-existent transaction) are silently ignored, as per the specification.

## Testing

The project uses unit tests to ensure the correctness of core functionality.

- **`TransactionDto` Parsing**: Tests verify that the `TryFrom` implementation correctly handles CSV data, including edge cases like leading/trailing whitespace in fields (e.g., `" deposit "` or `" 2.5 "`).
- **`process_transaction` Logic**: A table driven unit test used to validate business logic for all transaction types:
  - **Deposits** and **Withdrawals**: Test fund increases and decreases, including insufficient funds handling.
  - **Disputes** and **Resolves**: Test the movement of funds between `available` and `held` balances.
  - **Chargebacks**: Test the removal of funds and the locking of a client's account.
- **Mocked environment**: The tests use the concrete `InMemoryClientRepository` and `InMemoryTransactionLog` implementations to provide a realistic testing environment without external dependencies. Each test case sets up initial client and transaction states, processes a transaction, and asserts the final client state matches the expected outcome.
