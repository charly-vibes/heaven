//! Binding validation: the rules a binding file must satisfy.
//!
//! Purpose: refuse, at load time, every binding that could not work.
//! Responsibilities: command hygiene, declared `det` transitions, distinct
//! observed commands, evidence that can go stale and be withdrawn from every
//! reachable marking, and guards that can match their own text.
//! Rationale: a binding that loads but can never fire turns its silent
//! absence into the bug it was meant to catch.

use super::bindings::Bindings;
use super::bindings::invalid;
use super::command;
use crate::HeavenError;
use crate::model::{Kind, Transition};

/// Every rule a binding must satisfy; failures exit 2 at load time.
pub(super) fn check(b: &Bindings) -> Result<(), HeavenError> {
    for (name, commands) in b.observe.iter().chain(&b.guard) {
        check_commands(name, commands)?;
    }
    let bound = b.observe.keys().chain(b.guard.keys());
    for name in bound.chain(&b.change) {
        check_det(name, b.net.transition.get(name))?;
    }
    check_evidence(b)?;
    check_distinct(b)?;
    check_withdrawable(b)
}

fn check_commands(name: &str, commands: &[String]) -> Result<(), HeavenError> {
    if commands.is_empty() || commands.iter().any(|c| c.trim().is_empty()) {
        return Err(invalid(format!(
            "transition `{name}` is bound to an empty command"
        )));
    }
    Ok(())
}

fn check_det(name: &str, transition: Option<&Transition>) -> Result<(), HeavenError> {
    match transition.map(|t| t.kind) {
        Some(Kind::Det) => Ok(()),
        Some(kind) => Err(invalid(format!(
            "bound transition `{name}` is `{}`, only `det` can be bound",
            kind.kind_text()
        ))),
        None => Err(invalid(format!(
            "bound transition `{name}` is not declared in the net"
        ))),
    }
}

/// Observed evidence needs a `change` that can take it away.
fn check_evidence(b: &Bindings) -> Result<(), HeavenError> {
    let lasting = b
        .observe
        .keys()
        .flat_map(|name| b.outputs(name))
        .filter(|place| b.is_evidence(place))
        .find(|place| !b.change.iter().any(|c| withdraws(b, c, place)));
    lasting.map_or(Ok(()), |place| {
        Err(invalid(format!(
            "evidence place `{place}` cannot go stale: no `change` transition consumes it alone and produces no evidence"
        )))
    })
}

fn withdraws(b: &Bindings, change: &str, place: &str) -> bool {
    b.net
        .transition
        .get(change)
        .is_some_and(|t| t.from == [place] && !t.to.iter().any(|output| b.is_evidence(output)))
}

/// One command cannot stand for two transitions: the observed exit could not
/// say which one ran.
fn check_distinct(b: &Bindings) -> Result<(), HeavenError> {
    let bound: Vec<(&String, &String)> = b
        .observe
        .iter()
        .flat_map(|(name, commands)| commands.iter().map(move |c| (name, c)))
        .collect();
    bound
        .iter()
        .enumerate()
        .try_for_each(|(index, (name, bound_command))| once(&bound[..index], name, bound_command))
}

/// One command may stand for one transition only.
fn once<'a>(
    bound: &[(&'a String, &'a String)],
    name: &'a String,
    bound_command: &'a String,
) -> Result<(), HeavenError> {
    let text = command::normalize(bound_command);
    let clash = bound
        .iter()
        .find(|(_, other)| command::normalize(other) == text || *other == bound_command);
    match clash {
        Some((first, _)) => Err(invalid(format!(
            "`{bound_command}` is bound to `{first}` and `{name}`; a command must stand for one transition"
        ))),
        None => Ok(()),
    }
}

/// A reachable marking must always let the `change` transitions withdraw
/// their evidence: firing one on any reachable marking must not exceed a
/// declared capacity, which replay would refuse.
fn check_withdrawable(b: &Bindings) -> Result<(), HeavenError> {
    let markings = reachable(b);
    let stuck = markings
        .iter()
        .find(|marking| !withdrawal_clears(b, marking));
    match stuck {
        None => Ok(()),
        Some(_) => Err(invalid(
            "some reachable marking cannot be withdrawn from without exceeding a declared capacity; give the outputs a capacity or reorder the `change` transitions".to_owned(),
        )),
    }
}

/// Whether firing the `change` transitions, each while it holds a token,
/// clears every evidence place without ever exceeding a capacity.
fn withdrawal_clears(b: &Bindings, marking: &crate::semantics::Marking) -> bool {
    let mut left = marking.clone();
    b.change.iter().all(|change| drains(b, change, &mut left))
        && b.net
            .place
            .iter()
            .all(|(place, meta)| !meta.evidence || left.get(place).copied().unwrap_or(0) == 0)
}

/// Fires `change` until its input is empty; false when a capacity would be
/// exceeded, which replay refuses.
fn drains(b: &Bindings, change: &str, left: &mut crate::semantics::Marking) -> bool {
    let transition = &b.net.transition[change];
    let input = transition.from.first();
    while input.is_some_and(|place| left.get(place).copied().unwrap_or(0) > 0) {
        let over = transition.to.iter().any(|place| {
            !transition.from.contains(place)
                && left.get(place).copied().unwrap_or(0) + 1
                    > crate::semantics::ceiling(&b.net, place)
        });
        if over {
            return false;
        }
        crate::semantics::fire_unbounded(left, transition);
    }
    true
}

/// Every marking the net can reach, within the declared ceilings.
fn reachable(b: &Bindings) -> Vec<crate::semantics::Marking> {
    let mut space = Space {
        net: &b.net,
        found: vec![b.net.initial_marking()],
    };
    let mut index = 0;
    while index < space.found.len() {
        let marking = space.found[index].clone();
        b.net
            .transition
            .values()
            .filter(|t| crate::semantics::enabled(&b.net, &marking, t))
            .for_each(|t| space.fire(&marking, t));
        index += 1;
    }
    space.found
}

/// A growing set of markings; `fire` adds the ones it reaches first.
struct Space<'a> {
    net: &'a crate::model::NetDoc,
    found: Vec<crate::semantics::Marking>,
}

impl Space<'_> {
    fn fire(&mut self, marking: &crate::semantics::Marking, t: &crate::model::Transition) {
        let next = crate::semantics::fire(self.net, marking, t);
        if !self.found.contains(&next) {
            self.found.push(next);
        }
    }
}
