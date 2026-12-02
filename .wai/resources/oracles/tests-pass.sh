#!/usr/bin/env bash
# tests-pass oracle — the relevant test suite must be green.
# Exit 0 = pass, non-zero = fail. Failure reason goes to stderr.
set -uo pipefail

cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)"

echo "oracle tests-pass: running cargo test" >&2
if ! cargo test --quiet 2>&1 | tail -20; then
    echo "oracle tests-pass: cargo test failed" >&2
    exit 1
fi

# Fail if any test result line reports failures.
if cargo test --quiet 2>&1 | grep -q "test result: FAILED"; then
    echo "oracle tests-pass: failing tests detected" >&2
    exit 1
fi

echo "oracle tests-pass: green" >&2
exit 0
