//! Witness trail for `reach::explore`.
//!
//! Purpose: remember how each queued state was reached without copying a
//! path per state.
//!
//! Responsibilities:
//! - `Step`: one path segment — a transition name, or a failed `prob`
//!   attempt (`<t> (failed)`);
//! - `Link` / `Tip`: an immutable, shared parent-pointer list; a node keeps
//!   only its last link, and siblings share their common prefix;
//! - `extend` / `path`: add a step after a tip; rebuild the firing sequence
//!   of a tip on demand.
//!
//! Rationale: the search used to clone the whole path `Vec` into every
//! queued node. Witnesses are needed only for the few states that produce a
//! finding, so the path is rebuilt lazily by walking parents. Exploration is
//! breadth-first, so a path is a shortest one and its chain stays short.

use std::iter::successors;
use std::rc::Rc;

/// Path segment suffix marking a failed `prob` attempt.
const FAILED: &str = " (failed)";

/// One path segment: the transition and whether its `prob` attempt failed.
pub(super) struct Step<'a> {
    pub(super) name: &'a str,
    pub(super) failed: bool,
}

impl Step<'_> {
    fn text(&self) -> String {
        match self.failed {
            true => format!("{}{FAILED}", self.name),
            false => self.name.to_owned(),
        }
    }
}

pub(super) struct Link<'a> {
    parent: Tip<'a>,
    step: Step<'a>,
}

/// The last link of a firing sequence; `None` is the initial state.
pub(super) type Tip<'a> = Option<Rc<Link<'a>>>;

/// `step` appended after the sequence ending at `parent`.
pub(super) fn extend<'a>(parent: &Tip<'a>, step: Step<'a>) -> Tip<'a> {
    Some(Rc::new(Link {
        parent: parent.clone(),
        step,
    }))
}

/// The firing sequence ending at `tip`, oldest segment first.
pub(super) fn path(tip: &Tip) -> Vec<String> {
    let newest_first: Vec<String> = successors(tip.as_ref(), |link| link.parent.as_ref())
        .map(|link| link.step.text())
        .collect();
    newest_first.into_iter().rev().collect()
}
