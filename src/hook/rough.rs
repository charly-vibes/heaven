//! The fallback scan of a command line that did not balance.
//!
//! Purpose: still give the matcher segments when quotes or nesting fail.
//! Responsibilities: split on the usual separators and strip quote pairs.
//! Rationale: unclear text is matched loosely anyway, so the split only has
//! to be generous; precision is the clear path's job.

use super::shell::Segment;

/// Characters that end a simple command when the text is unclear.
const BREAKS: [char; 7] = ['\n', ';', '|', '&', '(', ')', '`'];

pub(super) fn segments(text: &str) -> Vec<Segment> {
    text.replace("\\\n", " ").split(BREAKS).map(words).collect()
}

fn words(piece: &str) -> Segment {
    piece
        .split_whitespace()
        .map(|w| w.trim_matches(['"', '\'']).to_owned())
        .collect()
}
