//! Fixture nets shared across the integration test binaries.
//!
//! Each const is a verbatim TOML net loaded from `fixtures/nets/` so that
//! test sources stay free of inline multi-line fixture strings.

// Each test target consumes only its subset of the shared nets.
#![allow(dead_code)]

pub const BAD_FIELDS: &str = include_str!("../fixtures/nets/bad_fields.toml");
pub const BOTH_CLASSES: &str = include_str!("../fixtures/nets/both_classes.toml");
pub const CLASHER: &str = include_str!("../fixtures/nets/clasher.toml");
pub const CLEAN: &str = include_str!("../fixtures/nets/clean.toml");
pub const COMMIT_GATE: &str = include_str!("../fixtures/nets/commit_gate.toml");
pub const DEADLOCK: &str = include_str!("../fixtures/nets/deadlock.toml");
pub const DET_NO_EXIT: &str = include_str!("../fixtures/nets/det_no_exit.toml");
pub const EXPLICIT_INITIAL: &str = include_str!("../fixtures/nets/explicit_initial.toml");
pub const FORGED_EVIDENCE: &str = include_str!("../fixtures/nets/forged_evidence.toml");
pub const FORGE_GROWTH: &str = include_str!("../fixtures/nets/forge_growth.toml");
pub const GATE_CLOSE: &str = include_str!("../fixtures/nets/gate_close.toml");
pub const GATED: &str = include_str!("../fixtures/nets/gated.toml");
pub const GROWTH: &str = include_str!("../fixtures/nets/growth.toml");
pub const KERNEL_DANGLING: &str = include_str!("../fixtures/nets/kernel_dangling.toml");
pub const LATE_TERMINAL: &str = include_str!("../fixtures/nets/late_terminal.toml");
pub const MERGE_AUTHOR_CAP: &str = include_str!("../fixtures/nets/merge_author_cap.toml");
pub const MERGE_REVIEWER_CAP: &str = include_str!("../fixtures/nets/merge_reviewer_cap.toml");
pub const PROB: &str = include_str!("../fixtures/nets/prob.toml");
pub const PROB_BAD_P: &str = include_str!("../fixtures/nets/prob_bad_p.toml");
pub const PROB_NO_P: &str = include_str!("../fixtures/nets/prob_no_p.toml");
pub const REVIEW_IN: &str = include_str!("../fixtures/nets/review_in.toml");
pub const REVIEW_OUT: &str = include_str!("../fixtures/nets/review_out.toml");
pub const SEM_NO_JUDGES: &str = include_str!("../fixtures/nets/sem_no_judges.toml");
pub const SEM_REVIEW: &str = include_str!("../fixtures/nets/sem_review.toml");
pub const SPLITPATH: &str = include_str!("../fixtures/nets/splitpath.toml");
pub const SYNC: &str = include_str!("../fixtures/nets/sync.toml");
pub const TESTS_THEN_LINT: &str = include_str!("../fixtures/nets/tests_then_lint.toml");
pub const CLI_BAD_FIELDS: &str = include_str!("../fixtures/nets/cli_bad_fields.toml");
pub const CLI_CLASHER: &str = include_str!("../fixtures/nets/cli_clasher.toml");
pub const CLI_DANGLING: &str = include_str!("../fixtures/nets/cli_dangling.toml");
pub const CLI_DET_NO_EXIT: &str = include_str!("../fixtures/nets/cli_det_no_exit.toml");
pub const CLI_FORGE: &str = include_str!("../fixtures/nets/cli_forge.toml");
pub const CLI_MERGE_AUTHOR: &str = include_str!("../fixtures/nets/cli_merge_author.toml");
pub const CLI_MERGE_REVIEWER: &str = include_str!("../fixtures/nets/cli_merge_reviewer.toml");
