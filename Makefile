.DEFAULT_GOAL := test-v

test:
	cargo clippy --all-targets
	cargo test

test-v:
	cargo clippy --all-targets
	RUST_LOG=trace cargo test -- --nocapture

run:
	RUST_LOG=info cargo run
