//! Composition: nets glue only through declared ports. Same-named places fuse
//! only if both documents declare them as ports with matching roles. An
//! accidental name clash is refused, never silently merged.

use crate::checks::{Finding, FindingKind, Label};
use crate::model::{NetDoc, PortDecl};
use std::collections::BTreeMap;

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

fn place_conflicts(a: &NetDoc, b: &NetDoc) -> Vec<Finding> {
    a.place
        .iter()
        .filter_map(|(name, pa)| {
            let pb = b.place.get(name)?;
            // Only two declared, compatible ports fuse; any other shared
            // place name is a conflict.
            let compatible = match (pa.port.as_ref(), pb.port.as_ref()) {
                (Some(pa), Some(pb)) => ports_compatible(pa, pb),
                _ => false,
            };
            (!compatible).then_some(Finding {
                kind: FindingKind::MergeConflict,
                label: Label::Proved,
                witness: format!(
                    "place `{name}` appears in both documents without compatible declared ports"
                ),
            })
        })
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

/// Fused port place: keep a's declaration (capacity may come from b).
fn merge_places(
    a: &BTreeMap<String, crate::model::Place>,
    b: &BTreeMap<String, crate::model::Place>,
) -> BTreeMap<String, crate::model::Place> {
    a.iter()
        .chain(b)
        .map(|(name, p)| {
            let p = match a.get(name) {
                // Fused: a's declaration, capacity filled from b when absent.
                Some(pa) => crate::model::Place {
                    capacity: pa.capacity.or(p.capacity),
                    ..pa.clone()
                },
                None => p.clone(),
            };
            (name.clone(), p)
        })
        .collect()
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
        initial: merge_maps(&a.net.initial, &b.net.initial),
    };
    let place = merge_places(&a.place, &b.place);
    let transition = merge_maps(&a.transition, &b.transition);
    let port = merge_maps(&a.port, &b.port);
    Ok(NetDoc {
        net,
        place,
        transition,
        port,
    })
}
