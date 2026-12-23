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
pub mod doctor;
pub mod gate;
pub mod hook;
pub mod merge;
pub mod model;
pub mod pnml;
pub mod prob;
pub mod reach;
pub mod replay;
pub mod retry;
pub mod semantics;
#[cfg(feature = "skill-format")]
pub mod skill;

/// PBT spike (heaven-i35): re-export the challenger engine so integration
/// tests can reach it — test targets cannot link the crate's own optional
/// dependencies. Inert unless `--features spike-hegel`. The hegeltest
/// *package*'s lib target is named `hegel` (like genesis-vibes → `genesis`),
/// so re-export it under the package name the tests use.
#[cfg(feature = "spike-hegel")]
pub use hegel as hegeltest;

/// Top-level error type. Every variant exits 2 (usage/environment error);
/// `Parse` is document and log syntax or validation, `Io` is file access, and
/// `Serialize` is envelope or TOML emission.
#[derive(Debug, thiserror::Error)]
pub enum HeavenError {
    #[error("parse error: {0}")]
    Parse(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialize error: {0}")]
    Serialize(String),
}
