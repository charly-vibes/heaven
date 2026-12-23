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

# Run with arguments (e.g., `just run check examples/verification.toml`)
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

# Rewrite files to the standard format
fmt:
    cargo fmt

# Format check, without rewriting files
fmt-check:
    cargo fmt --check

# Lint (warnings are errors)
lint:
    cargo clippy --all-targets --all-features -- -D warnings

# Full CI pipeline
ci: fmt-check lint test
    pretender check

# === Docs ===

# Generate the book pages that are never committed: specs and release status
docs-src:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p docs/src/specs
    for dir in openspec/specs/*/; do
        cp "$dir/spec.md" "docs/src/specs/$(basename "$dir").md"
    done
    version=$(grep -m1 '^version' Cargo.toml | sed 's/version = "\(.*\)"/\1/')
    ref=${GITHUB_REF_NAME:-$(git rev-parse --abbrev-ref HEAD)}
    sha=${GITHUB_SHA:-$(git rev-parse HEAD)}
    cat > docs/src/release.md <<EOF
    # Release status

    Generated from \`Cargo.toml\` when the book is built.

    - **Version:** v${version}
    - **Built from:** ${ref} @ ${sha::7}
    EOF

# Render the documented nets to SVG, then build the book and check its links
docs: docs-src
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build -q
    mkdir -p docs/src/diagrams
    for net in examples/commit-gate.toml examples/verification.toml \
        examples/timeout-reconcile.toml \
        tests/fixtures/skills/canonical/claude-api.toml; do
        name=$(basename "$net" .toml)
        ./target/debug/heaven diagram "$net" --format dot | dot -Tsvg \
            | sed -e 's/fill="black"/fill="currentColor"/g' \
                  -e 's/stroke="black"/stroke="currentColor"/g' \
                  -e 's/fill="white"/fill="none"/g' \
            > "docs/src/diagrams/$name.svg"
    done
    mdbook build
    python3 scripts/build-publications.py
    cp llms.txt llm.txt book/
    python3 scripts/check-links.py

# === Record (kaya) ===

# Capture wai artifacts and commits, then rebuild the committed projections.
# Skips a dirty tree, so a capture never covers half-finished work.
record-capture:
    #!/usr/bin/env bash
    set -euo pipefail
    exec 9>.kaya/capture.lock
    flock 9
    if [ -n "$(git status --porcelain)" ]; then
        echo "record-capture: SKIP - working tree is dirty; commit or stash first"
        exit 0
    fi
    kaya import wai --project heaven
    kaya import git --project heaven --exclude-message-prefix "chore(record):"
    kaya build
    kaya publish

# Verify the committed record against its projections without writing
record-verify:
    kaya check

# Verify the record, then report capture lag (mode warn|fail)
record-check mode="warn" bound="60": record-verify
    python3 scripts/record-lag.py --mode {{mode}} --bound {{bound}}
