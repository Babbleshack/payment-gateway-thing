.DEFAULT_GOAL := test-v

KAFKA_CONTAINER_NAME = kafka

test:
	cargo clippy --workspace --all-targets
	cargo test --workspace

test-v:
	cargo clippy --workspace --all-targets
	RUST_LOG=trace cargo test --workspace -- --nocapture

run:
	RUST_LOG=info cargo run

start-kafka:
	docker run -d --name=$(KAFKA_CONTAINER_NAME) -p 9092:9092 apache/kafka

get-kafka-cluster-id:
	docker exec -ti $(KAFKA_CONTAINER_NAME) /opt/kafka/bin/kafka-cluster.sh cluster-id --bootstrap-server :9092

