//! heaven — SkillNet for the charly-vibes suite.
//!
//! Model, check, and enforce agent skills as typed Petri nets.
//! Nets split each skill into deterministic (`det`), probabilistic (`prob`),
//! and semantic (`sem`) transitions; evidence places may only be produced by
//! `det` transitions (token provenance); nets compose only through declared
//! ports. Checking is bounded and honest: budget exhaustion reports UNKNOWN,
//! never a clean pass.

pub mod checks;
pub mod cli;
pub mod diagram;
pub mod merge;
pub mod model;
pub mod reach;
pub mod replay;

/// Top-level error type.
#[derive(Debug, thiserror::Error)]
pub enum HeavenError {
    #[error("parse error: {0}")]
    Parse(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
