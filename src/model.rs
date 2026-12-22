//! Net document model and strict TOML parsing.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Parsed, validated net document. Unknown fields are rejected.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NetDoc {
    pub net: NetMeta,
    #[serde(default)]
    pub place: BTreeMap<String, Place>,
    #[serde(default)]
    pub transition: BTreeMap<String, Transition>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NetMeta {
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    /// Places that make a leaf marking terminal (clean stop, not a deadlock).
    #[serde(default)]
    pub terminal: Vec<String>,
    /// Explicit initial token counts. When absent, every place that never
    /// appears in any transition's `out` starts with one token.
    #[serde(default)]
    pub initial: BTreeMap<String, usize>,
}

fn default_version() -> String {
    "0.1.0".to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<usize>,
    /// Evidence place: only `det` transitions may produce tokens here.
    #[serde(default)]
    pub evidence: bool,
    /// Gate: producing into this place requires the prior place to have been
    /// marked earlier on the same run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<Gate>,
    /// Composition port: this document connects at the seam through this place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<PortDecl>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    pub requires_prior: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub kind: Kind,
    /// `det`: required exit code the transition's operation must report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_exit: Option<i64>,
    /// `sem`: identities allowed to vouch for the semantic judgment.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub judges: Vec<String>,
    /// `prob`: declared probability in [0, 1] (a guess, not a measurement).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p: Option<f64>,
    /// Declared remote-outcome uncertainty: `outcome = "unknown"` marks a
    /// transition whose operation may have taken effect remotely even though
    /// its local result is unresolved (e.g. a timed-out request). Absent —
    /// the only v0.1 shape — means the outcome is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// Places consumed.
    #[serde(rename = "in", default, skip_serializing_if = "Vec::is_empty")]
    pub from: Vec<String>,
    /// Places produced.
    #[serde(rename = "out", default, skip_serializing_if = "Vec::is_empty")]
    pub to: Vec<String>,
}

impl Transition {
    /// True when the transition declares `outcome = "unknown"` — its remote
    /// effect is unresolved and downstream success cannot be proved from it.
    pub fn outcome_unknown(&self) -> bool {
        self.outcome.as_deref() == Some("unknown")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Det,
    Sem,
    Prob,
}

impl Kind {
    /// Lowercase text for messages (serializes the same way).
    pub fn kind_text(self) -> &'static str {
        match self {
            Kind::Det => "det",
            Kind::Sem => "sem",
            Kind::Prob => "prob",
        }
    }
}

/// Port declaration (`port = {...}` on a place).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PortDecl {
    /// "in", "out", or "io" — how this document connects at the seam.
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<usize>,
}

fn parse_err(msg: String) -> crate::HeavenError {
    crate::HeavenError::Parse(msg)
}

/// Kind-specific requirements: `det` requires `expect_exit`; `sem` requires
/// non-empty `judges`; `prob` requires `p` in [0, 1].
fn validate_kind(name: &str, t: &Transition) -> Result<(), crate::HeavenError> {
    match t.kind {
        Kind::Det if t.expect_exit.is_none() => Err(parse_err(format!(
            "transition `{name}`: kind \"det\" requires expect_exit"
        ))),
        Kind::Sem if t.judges.is_empty() => Err(parse_err(format!(
            "transition `{name}`: kind \"sem\" requires non-empty judges"
        ))),
        Kind::Prob => validate_prob(name, t.p),
        _ => Ok(()),
    }
}

fn validate_prob(name: &str, p: Option<f64>) -> Result<(), crate::HeavenError> {
    match p {
        None => Err(parse_err(format!(
            "transition `{name}`: kind \"prob\" requires p"
        ))),
        Some(p) if !(0.0..=1.0).contains(&p) => Err(parse_err(format!(
            "transition `{name}`: prob p must be within [0, 1], got {p}"
        ))),
        Some(_) => Ok(()),
    }
}

/// `outcome`, when present, must be `"unknown"`.
fn validate_outcome(name: &str, t: &Transition) -> Result<(), crate::HeavenError> {
    if t.outcome.as_deref().is_some_and(|o| o != "unknown") {
        return Err(parse_err(format!(
            "transition `{name}`: outcome must be \"unknown\", got \"{}\"",
            t.outcome.as_deref().unwrap_or_default()
        )));
    }
    Ok(())
}

/// A transition may list a place at most once per `in`/`out` list.
fn validate_unique_arcs(
    name: &str,
    side: &str,
    places: &[String],
) -> Result<(), crate::HeavenError> {
    for (i, p) in places.iter().enumerate() {
        if places[..i].contains(p) {
            return Err(parse_err(format!(
                "transition `{name}` lists place `{p}` more than once in `{side}`"
            )));
        }
    }
    Ok(())
}

fn validate_transition(name: &str, t: &Transition) -> Result<(), crate::HeavenError> {
    validate_kind(name, t)?;
    validate_outcome(name, t)
}

impl NetDoc {
    /// Parse a net document from TOML text, validating kind invariants:
    /// `det` requires `expect_exit`; `sem` requires non-empty `judges`;
    /// `prob` requires `p` in [0, 1]; `outcome`, when present, must be
    /// `"unknown"`. Unknown fields are rejected.
    pub fn parse(text: &str) -> Result<Self, crate::HeavenError> {
        let doc: NetDoc =
            toml::from_str(text).map_err(|e| crate::HeavenError::Parse(e.to_string()))?;
        for name in doc.transition.keys() {
            if doc.place.contains_key(name) {
                return Err(parse_err(format!(
                    "`{name}` is declared as both a place and a transition"
                )));
            }
        }
        for (name, t) in &doc.transition {
            validate_transition(name, t)?;
            validate_unique_arcs(name, "in", &t.from)?;
            validate_unique_arcs(name, "out", &t.to)?;
        }
        Ok(doc)
    }

    /// Places with no incoming arcs — the auto-source places.
    pub fn source_places(&self) -> Vec<String> {
        self.place
            .keys()
            .filter(|p| !self.transition.values().any(|t| t.to.contains(p)))
            .cloned()
            .collect()
    }

    /// Initial marking: explicit `[net.initial]` counts, else auto-sources
    /// (places with no incoming arcs) start with one token.
    pub fn initial_marking(&self) -> BTreeMap<String, usize> {
        if !self.net.initial.is_empty() {
            // Zero counts seed no token (and so never satisfy a gate prior).
            return self
                .net
                .initial
                .iter()
                .filter(|(_, n)| **n > 0)
                .map(|(p, &n)| (p.clone(), n))
                .collect();
        }
        self.source_places().into_iter().map(|p| (p, 1)).collect()
    }
}
