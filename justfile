# heaven — dev commands
#
# Same commands run locally and in CI for consistent diagnostics.
# Run `just` for default (build + test), `just ci` for full pipeline.

set shell := ["bash", "-uc"]

# Default: build and test
default: build test

# === Build Commands ===

# Build debug binary
build:
    cargo build

# Build release binary (optimized)
build-release:
    cargo build --release

# Run with arguments (e.g., `just run check examples/tdd.toml`)
run *args:
    cargo run -- {{args}}

# Install locally to ~/.cargo/bin
install:
    cargo install --path .

# === Test Commands ===

# Full test suite
test:
    cargo test --all-features

# === Quality Gates ===

# Format check
fmt:
    cargo fmt --check

# Lint (warnings are errors)
lint:
    cargo clippy --all-targets --all-features -- -D warnings

# Full CI pipeline
ci: fmt lint test
    pretender check
