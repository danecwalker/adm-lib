.PHONY: build build-rs485 test clippy fmt fmt-check check clean

build:
	cargo build

build-rs485:
	cargo build --features rs485

test:
	cargo test --features rs485

clippy:
	cargo clippy --features rs485 -- -D warnings

fmt:
	cargo fmt

fmt-check:
	cargo fmt -- --check

check: fmt-check clippy test

clean:
	cargo clean
