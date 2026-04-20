# adm-lib

## Build & Test Commands

```sh
# Build with no features (empty lib)
cargo build

# Build with RS485 feature
cargo build --features rs485

# Run tests
cargo test --features rs485

# Lint
cargo clippy --features rs485 -- -D warnings

# Format
cargo fmt

# Format check
cargo fmt -- --check

# All checks
make check
```

## Code Style

- Use `thiserror` for error types.
- Use `log` for logging (not `println!`).
- Feature-gate modules in `src/lib.rs` with `#[cfg(feature = "...")]`.
- Heavy async dependencies (`tokio`, `tokio-modbus`, `tokio-serial`) must be optional, gated behind features.
- `log` and `thiserror` are always-on (lightweight, no async runtime).
- Follow existing patterns in sibling projects (`rtu`, `rtuble`).
