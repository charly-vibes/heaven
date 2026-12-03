//! The five EARS patterns (specodelic Revision 23), shape-only: keyword
//! sequence and non-empty slots; word choice inside slots is never judged.
//!
//! Ubiquitous `THE <s> SHALL <r>`; Event-Driven `WHEN <t> THE <s> SHALL <r>`;
//! State-Driven `WHILE <st> THE <s> SHALL <r>`; Unwanted-Behavior
//! `IF <c> THEN THE <s> SHALL <r>` (also `WHEN <t> THEN <s> SHALL <r>`);
//! Optional-Feature `WHERE <f> IS INCLUDED THE <s> SHALL <r>`.

/// The shape vocabulary a rejected statement is reported against.
pub(crate) const EARS_SHAPES: &str = "accepted shapes: `THE <system> SHALL <response>`; \
`WHEN <trigger> THE <system> SHALL <response>`; \
`WHILE <state> THE <system> SHALL <response>`; \
`IF <condition> THEN THE <system> SHALL <response>` \
(or `WHEN <trigger> THEN <system> SHALL <response>`); \
`WHERE <feature> IS INCLUDED THE <system> SHALL <response>`";

/// Each keyword occurs, at a word boundary, after the previous one.
/// Keywords may abut (`…IS INCLUDED THE…`), so matching is
/// boundary-based rather than space-padded.
fn ordered(s: &str, kws: &[&str]) -> bool {
    kws.iter()
        .try_fold(0usize, |pos, kw| find_bounded(s, pos, kw.trim()))
        .is_some()
}

/// Find `kw` at a word boundary at or after `from`; return the offset one
/// past its end so chained searches cannot re-match inside the same word.
fn find_bounded(s: &str, from: usize, kw: &str) -> Option<usize> {
    let mut from = from;
    while let Some(i) = s[from..].find(kw) {
        let abs = from + i;
        let after = abs + kw.len();
        let bounded = (abs == 0 || s[..abs].ends_with(char::is_whitespace))
            && (after == s.len() || s[after..].starts_with(char::is_whitespace));
        if bounded {
            return Some(after);
        }
        from = after;
    }
    None
}

/// Match `s` against one pattern's keyword chain after its lead keyword.
fn matches_after(s: &str, kws: &[&str]) -> bool {
    ordered(s, kws)
}

pub fn ears_matches(statement: &str) -> bool {
    let s = statement.trim();
    if !s.contains(" SHALL ") {
        return false;
    }
    if let Some(rest) = s.strip_prefix("WHERE ") {
        return matches_after(rest, &[" IS INCLUDED ", " THE ", " SHALL "]);
    }
    if let Some(rest) = s.strip_prefix("WHEN ") {
        // Event-Driven (WHEN … THE … SHALL) or the Unwanted-Behavior alias
        // (WHEN … THEN … SHALL).
        return matches_after(rest, &[" THE ", " SHALL "])
            || matches_after(rest, &[" THEN ", " SHALL "]);
    }
    if let Some(rest) = s.strip_prefix("WHILE ") {
        return matches_after(rest, &[" THE ", " SHALL "]);
    }
    if let Some(rest) = s.strip_prefix("IF ") {
        return matches_after(rest, &[" THEN ", " SHALL "]);
    }
    s.starts_with("THE ")
}
