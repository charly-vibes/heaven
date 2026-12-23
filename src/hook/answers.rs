//! The words the hook answers with.
//!
//! Purpose: keep every sentence an agent or a user reads in one place.
//! Responsibilities: name the net and the transition, and say what would let
//! the step through, for the deny, the block, and the halted cases.
//! Rationale: the wording is the hook's interface; changing it must not mean
//! touching the decision code.

use super::Desk;
use crate::gate::{Decision, Request, Verdict};

/// What happened to a guarded command that already ran, or, when its exit is
/// not `certain`, may have.
pub(super) fn aftermath(certain: bool, verdict: Verdict) -> String {
    let went = if certain { "went" } else { "may have gone" };
    let how = match verdict {
        Verdict::Halted => "unchecked",
        _ => "although files changed since the last passing run",
    };
    format!("the command {went} through {how}")
}

impl Desk<'_> {
    pub(super) fn refusal(&self, request: &Request, decision: &Decision) -> String {
        let remedy = match decision.decision {
            Verdict::Halted => self.distrust(request),
            _ => self.remedy(request),
        };
        format!(
            "net `{}` does not allow `{}`: {}. {remedy}",
            self.bindings.net.net.name,
            request.event.transition,
            decision.reason.as_deref().unwrap_or("no reason given"),
        )
    }

    /// Blames the net when it halts even an empty log, else the log.
    pub(super) fn distrust(&self, request: &Request) -> String {
        let fresh = crate::gate::decide(&self.bindings.net, &[], request);
        if fresh.decision == Verdict::Halted {
            return "The net fails its static checks; ask the user to fix it.".to_owned();
        }
        format!(
            "The session log contradicts the net; ask the user to inspect {}.",
            self.session.log_path.display()
        )
    }

    pub(super) fn remedy(&self, request: &Request) -> String {
        let (state, _) =
            crate::replay::replay_state(&self.bindings.net, &self.session.events, None);
        match self
            .bindings
            .enabled_producer(&request.event.transition, state.marking())
        {
            Some(command) => format!(
                "To continue, run `{command}` as its own command, without pipes or chaining, then retry."
            ),
            None => self.every_producer(request),
        }
    }

    /// No observed step is reachable right now: name everything that can
    /// produce what the blocked step needs.
    pub(super) fn every_producer(&self, request: &Request) -> String {
        let commands = self.bindings.producers(&request.event.transition);
        if commands.is_empty() {
            return "No observed command produces what it needs.".to_owned();
        }
        format!(
            "To continue, run one of `{}` as its own command, without pipes or chaining, then retry.",
            commands.join("`, `")
        )
    }
}
