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

## Technologies Used

- **`tokio`**: The asynchronous runtime that powers the entire application. It enables non-blocking I/O for efficiently processing streams of transactions and managing concurrent operations.
- **`fastnum::UD256`**: A high-precision overflow-safe decimal type used for all monetary calculations. This ensures financial accuracy by avoiding the floating-point precision errors common with `f32` or `f64`.
- **`csv-async`**: An asynchronous library for reading and deserializing CSV files. It allows the `PaymentDataLoader` to stream transaction data directly from the input file.
- **`thiserror`**: Simplifies the creation of custom, informative error types (like `PaymentProcessorError`), making error handling clear and consistent throughout the codebase.
- **`tracing`**: A framework for structured logging. It provides detailed logs for debugging and monitoring, output controlled by the `RUST_LOG` environment variable.
- **`async-trait`**: Enables the definition of asynchronous functions within traits (e.g., `ClientRepository`, `TransactionLog`), which is required for the projects modular and testable design.
- **`futures`**: Provides abstractions for working with asynchronous streams and executors and used in conjunction with `tokio` for stream processing.
- **`clap`**: A library for parsing command-line arguments. It is used to handle the input file path as a positional argument providing a user-friendly CLI with automatic help generation.

### Asynchronous Streams with `futures`

The application uses asynchronous streams from the `futures` crate to process transaction data efficiently and handle I/O operations without blocking.

- **`Stream` Trait**: The core concept is the `Stream` trait, which is the asynchronous equivalent of an iterator. It produces a sequence of values over time, allowing the `PaymentProcessor` to consume transactions as they are read from the input source.
- **Efficient Data Loading**: The `PaymentDataLoader` returns a `Pin<Box<dyn Stream<Item = Result<Transaction, PaymentProcessorError>> + Send>>`. This means the data loader can asynchronously read and parse the CSV file, yielding transactions one by one. This is important for handling large input files without loading the entire dataset into memory at once.
- **Integration with `tokio`**: The `csv-async` library produces a stream of CSV records. This stream is then transformed (via combinators) into a stream of `Transaction` objects. The `process_transactions` function uses `TryStreamExt::try_for_each` to execute a asynchronous closure on each transaction as it becomes available for processing each transactionjjkj.
- **Benefits**: Using streams provides backpressure, composability, and configurable performance. It allows the application to start processing the first transaction immediately after it's parsed, rather than waiting for the entire file to be loaded making the system more responsive and memory-efficient.
