//! Composition: nets glue only through declared ports. Same-named places fuse
//! only if both documents declare them as ports with matching roles. An
//! accidental name clash is refused, never silently merged.

use crate::checks::{Finding, FindingKind, Label};
use crate::model::{NetDoc, Place, PortDecl};
use std::collections::{BTreeMap, BTreeSet};

/// Roles are compatible when one side produces and the other consumes
/// ("out"+"in"), or either side is bidirectional ("io").
fn roles_compatible(a: &str, b: &str) -> bool {
    matches!(
        (a, b),
        ("out", "in")
            | ("in", "out")
            | ("io", "io")
            | ("io", "in")
            | ("io", "out")
            | ("in", "io")
            | ("out", "io")
    )
}

/// Place ports at the seam are compatible when both declare ports with
/// compatible roles and no conflicting capacities.
fn ports_compatible(pa: &PortDecl, pb: &PortDecl) -> bool {
    roles_compatible(&pa.role, &pb.role)
        && (pa.capacity.is_none() || pb.capacity.is_none() || pa.capacity == pb.capacity)
}

/// Conflict on a same-named place pair, or `None` when they fuse cleanly:
/// both must be compatible ports, and any two gates must share a prior.
fn pair_conflict(name: &str, pa: &Place, pb: &Place) -> Option<Finding> {
    let witness = match (pa.port.as_ref(), pb.port.as_ref()) {
        (Some(xa), Some(xb)) if ports_compatible(xa, xb) => gate_witness(name, pa, pb)?,
        _ => format!("place `{name}` appears in both documents without compatible declared ports"),
    };
    Some(Finding {
        kind: FindingKind::MergeConflict,
        label: Label::Proved,
        witness,
    })
}

/// Witness for two fused places gated on different priors.
fn gate_witness(name: &str, pa: &Place, pb: &Place) -> Option<String> {
    let (ga, gb) = (pa.gate.as_ref()?, pb.gate.as_ref()?);
    (ga.requires_prior != gb.requires_prior).then(|| {
        format!(
            "place `{name}` is gated on different priors: `{}` vs `{}`",
            ga.requires_prior, gb.requires_prior
        )
    })
}

fn place_conflicts(a: &NetDoc, b: &NetDoc) -> Vec<Finding> {
    a.place
        .iter()
        .filter_map(|(name, pa)| pair_conflict(name, pa, b.place.get(name)?))
        .collect()
}

fn transition_conflicts(a: &NetDoc, b: &NetDoc) -> Vec<Finding> {
    a.transition
        .keys()
        .filter(|name| b.transition.contains_key(*name))
        .map(|name| Finding {
            kind: FindingKind::MergeConflict,
            label: Label::Proved,
            witness: format!("transition `{name}` declared in both documents"),
        })
        .collect()
}

/// Fused port place: `a`'s declaration, with capacity backfilled from `b` and
/// evidence / gate protection unioned from both sides.
fn fuse_place(pa: &Place, pb: &Place) -> Place {
    Place {
        capacity: pa.capacity.or(pb.capacity),
        evidence: pa.evidence || pb.evidence,
        gate: pa.gate.clone().or_else(|| pb.gate.clone()),
        ..pa.clone()
    }
}

fn merge_places(
    a: &BTreeMap<String, Place>,
    b: &BTreeMap<String, Place>,
) -> BTreeMap<String, Place> {
    let from_a = a.iter().map(|(n, pa)| match b.get(n) {
        Some(pb) => (n.clone(), fuse_place(pa, pb)),
        None => (n.clone(), pa.clone()),
    });
    let only_b = b
        .iter()
        .filter(|(n, _)| !a.contains_key(*n))
        .map(|(n, p)| (n.clone(), p.clone()));
    from_a.chain(only_b).collect()
}

/// Union of two maps; on key clash, b's value wins.
fn merge_maps<K: Ord + Clone, V: Clone>(a: &BTreeMap<K, V>, b: &BTreeMap<K, V>) -> BTreeMap<K, V> {
    a.iter()
        .chain(b)
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// a's terminals, then b's not already present (order-preserving union).
fn merge_terminals(a: &[String], b: &[String]) -> Vec<String> {
    let mut terminal = a.to_vec();
    for t in b {
        if !terminal.contains(t) {
            terminal.push(t.clone());
        }
    }
    terminal
}

/// One side's effective seeding: its explicit table, or, when implicit, one
/// token in each of its places that is a source in the glued net (so a fused
/// input port, produced by the other side, is unseeded).
fn effective_initial(d: &NetDoc, sources: &BTreeSet<String>) -> BTreeMap<String, usize> {
    if !d.net.initial.is_empty() {
        return d.net.initial.clone();
    }
    d.place
        .keys()
        .filter(|p| sources.contains(*p))
        .map(|p| (p.clone(), 1))
        .collect()
}

/// Effective initial marking of the glued net. Both sides implicit: stays
/// implicit (empty). Otherwise the right-biased union (`b` wins) of each
/// side's effective table.
fn merged_initial(a: &NetDoc, b: &NetDoc, glued: &NetDoc) -> BTreeMap<String, usize> {
    if a.net.initial.is_empty() && b.net.initial.is_empty() {
        return BTreeMap::new();
    }
    let sources: BTreeSet<String> = glued.source_places().into_iter().collect();
    merge_maps(
        &effective_initial(a, &sources),
        &effective_initial(b, &sources),
    )
}

/// Glue two net documents along shared declared ports.
pub fn merge(a: &NetDoc, b: &NetDoc) -> Result<NetDoc, Vec<Finding>> {
    let conflicts = [place_conflicts(a, b), transition_conflicts(a, b)].concat();
    if !conflicts.is_empty() {
        return Err(conflicts);
    }

    let net = crate::model::NetMeta {
        name: format!("{}+{}", a.net.name, b.net.name),
        version: a.net.version.clone(),
        terminal: merge_terminals(&a.net.terminal, &b.net.terminal),
        initial: BTreeMap::new(),
    };
    let mut glued = NetDoc {
        net,
        place: merge_places(&a.place, &b.place),
        transition: merge_maps(&a.transition, &b.transition),
    };
    glued.net.initial = merged_initial(a, b, &glued);
    Ok(glued)
}
