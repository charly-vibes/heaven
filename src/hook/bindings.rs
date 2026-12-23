//! The binding file: which commands stand for which transitions.
//!
//! Purpose: load the TOML that ties a net to shell commands.
//! Responsibilities: read the file and its net, expose the digest the session
//! log is tagged with, and answer questions about bound transitions.
//! Rationale: every rule the file must satisfy lives in [`super::valid`], so
//! loading stays small and the rules stay testable in one place.

use super::command::Commands;
use super::valid;
use crate::HeavenError;
use crate::replay::ReplayEvent;
use serde::Deserialize;
use std::path::Path;

/// The actor recorded for events this hook observes.
pub(super) const ACTOR: &str = "claude-code";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BindingFile {
    net: String,
    change: Option<Names>,
    #[serde(default)]
    observe: Commands,
    #[serde(default)]
    guard: Commands,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Names {
    One(String),
    Many(Vec<String>),
}

impl Names {
    fn into_vec(self) -> Vec<String> {
        match self {
            Names::One(name) => vec![name],
            Names::Many(names) => names,
        }
    }
}

/// A validated binding file with its net loaded.
pub(super) struct Bindings {
    pub net: crate::model::NetDoc,
    /// SHA-256 of the net file, so a session can notice it changed.
    pub net_digest: String,
    pub change: Vec<String>,
    pub observe: Commands,
    pub guard: Commands,
}

impl Bindings {
    pub fn load(path: &Path) -> Result<Self, HeavenError> {
        let file: BindingFile = toml::from_str(&read(path)?)
            .map_err(|e| invalid(format!("{}: {e}", path.display())))?;
        let net_path = path.parent().unwrap_or(Path::new("")).join(&file.net);
        let net_text = read(&net_path)?;
        let bindings = Bindings {
            net: crate::model::NetDoc::parse(&net_text)?,
            net_digest: super::digest::sha256(net_text.as_bytes()),
            change: file.change.map(Names::into_vec).unwrap_or_default(),
            observe: file.observe,
            guard: file.guard,
        };
        valid::check(&bindings)?;
        Ok(bindings)
    }

    pub fn expect_exit(&self, name: &str) -> Option<i64> {
        self.net.transition.get(name)?.expect_exit
    }

    /// The event a successful run of `name` would log.
    pub fn completed(&self, name: &str) -> ReplayEvent {
        ReplayEvent {
            transition: name.to_owned(),
            exit: self.expect_exit(name),
            actor: Some(ACTOR.to_owned()),
        }
    }

    pub(super) fn is_evidence(&self, place: &str) -> bool {
        self.net.place.get(place).is_some_and(|p| p.evidence)
    }

    pub(super) fn outputs(&self, name: &str) -> &[String] {
        let transition = self.net.transition.get(name);
        transition.map(|t| t.to.as_slice()).unwrap_or_default()
    }

    /// The places `name` consumes, plus the priors its outputs' gates need.
    pub(super) fn needs(&self, name: &str) -> Vec<&String> {
        let priors = self
            .outputs(name)
            .iter()
            .filter_map(|p| self.net.place.get(p)?.gate.as_ref())
            .map(|gate| &gate.requires_prior);
        let inputs = self.net.transition.get(name).into_iter();
        inputs.flat_map(|t| &t.from).chain(priors).collect()
    }

    /// Observed commands that mark an input, or a gate prior, of `name`.
    pub fn producers(&self, name: &str) -> Vec<&str> {
        self.producer_transitions(name)
            .iter()
            .flat_map(|source| {
                self.observe
                    .get(source)
                    .into_iter()
                    .flat_map(|commands| commands.iter().map(String::as_str))
            })
            .collect()
    }

    /// The first observed transition, nearest to `name` first, that is
    /// enabled in `marking`; the step whose command the denial should name.
    pub fn enabled_producer(
        &self,
        name: &str,
        marking: &crate::semantics::Marking,
    ) -> Option<String> {
        for source in self.producer_transitions(name) {
            let enabled = self
                .net
                .transition
                .get(source.as_str())
                .is_some_and(|t| crate::semantics::enabled(&self.net, marking, t));
            if enabled {
                return self.observe.get(source.as_str())?.first().cloned();
            }
        }
        None
    }

    /// Observed transitions that feed `name`'s inputs or gate priors, nearest
    /// first. `name` itself, and transitions nothing observed feeds, are left
    /// out; a chain walks back through unobserved producers. Every transition
    /// is visited once, so a self-looping guard cannot spin the walk.
    pub fn producer_transitions(&self, name: &str) -> Vec<String> {
        let mut walk = Walk {
            order: Vec::new(),
            visited: vec![name.to_owned()],
            frontier: vec![name.to_owned()],
        };
        while let Some(current) = walk.frontier.pop() {
            let places = self.needs(current.as_str());
            places.iter().for_each(|place| self.feed(place, &mut walk));
        }
        walk.order
    }

    /// Records what `place` feeds into; every source is walked back through,
    /// observed or not, since an observed step may need an earlier one.
    fn feed(&self, place: &String, walk: &mut Walk) {
        for source in self.feeds(place) {
            if walk.visited.iter().any(|seen| seen == source) {
                continue;
            }
            walk.visited.push(source.to_owned());
            if self.observe.contains_key(source) {
                walk.order.push(source.to_owned());
            }
            walk.frontier.push(source.to_owned());
        }
    }

    /// Observed and unobserved transitions that produce into `place`.
    fn feeds<'a>(&'a self, place: &'a String) -> Vec<&'a str> {
        self.net
            .transition
            .iter()
            .filter(|(_, t)| t.to.contains(place))
            .map(|(name, _)| name.as_str())
            .collect()
    }
}

/// The state of one walk backwards from a blocked transition.
struct Walk {
    /// Observed transitions, in the order they were reached.
    order: Vec<String>,
    /// Every transition already stepped through, self-loops included.
    visited: Vec<String>,
    /// Transitions still to walk back through.
    frontier: Vec<String>,
}

fn read(path: &Path) -> Result<String, HeavenError> {
    std::fs::read_to_string(path).map_err(|e| {
        let text = format!("{}: {e}", path.display());
        std::io::Error::new(e.kind(), text).into()
    })
}

pub(super) fn invalid(text: String) -> HeavenError {
    HeavenError::Parse(text)
}
