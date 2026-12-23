//! Shared fixtures and helpers for the integration tests.
//!
//! Fixture nets live in `fixtures/nets/*.toml` and are exposed as consts in
//! [`common::nets`]; helpers here keep `.unwrap()`/`.expect()` calls out of
//! the individual test files.

// Every test target compiles this module, but each uses only its subset —
// the unused remainder is expected, not a finding.
#![allow(dead_code)]

use heaven::model::NetDoc;

pub mod cli;
pub mod hook;
pub mod nets;
pub mod reference_bfs;

/// Unwraps a `Result` with the given panic message.
pub fn expect_some<T>(value: Option<T>, msg: &str) -> T {
    value.expect(msg)
}

/// Parses a fixture net, panicking with a fixed message if it is invalid.
pub fn parse(toml: &str) -> NetDoc {
    expect_some(NetDoc::parse(toml).ok(), "fixture net parses")
}
