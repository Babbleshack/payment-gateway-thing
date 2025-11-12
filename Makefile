.DEFAULT_GOAL := test-v

test:
	cargo clippy --all-targets
	RUST_LOG=debug cargo test

test-v:
	cargo clippy --all-targets
	RUST_LOG=debug cargo test -- --nocapture

run:
	RUST_LOG=info cargo run
