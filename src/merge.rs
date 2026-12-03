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

/// Glue two net documents along shared declared ports.
pub fn merge(a: &NetDoc, b: &NetDoc) -> Result<NetDoc, Vec<Finding>> {
    let conflicts = [place_conflicts(a, b), transition_conflicts(a, b)].concat();
    if !conflicts.is_empty() {
        return Err(conflicts);
    }

    for (name, pa) in &a.place {
        if let Some(pb) = b.place.get(name) {
            let compatible = match (&pa.port, &pb.port) {
                (Some(pa), Some(pb)) => {
                    roles_compatible(&pa.role, &pb.role)
                        && (pa.capacity.is_none()
                            || pb.capacity.is_none()
                            || pa.capacity == pb.capacity)
                }
                _ => false,
            };
            if !compatible {
                conflicts.push(Finding {
                    kind: FindingKind::MergeConflict,
                    label: Label::Proved,
                    witness: format!(
                        "place `{name}` appears in both documents without compatible declared ports"
                    ),
                });
            }
        }
    }
    for name in a.transition.keys() {
        if b.transition.contains_key(name) {
            conflicts.push(Finding {
                kind: FindingKind::MergeConflict,
                label: Label::Proved,
                witness: format!("transition `{name}` declared in both documents"),
            });
        }
    }
    if !conflicts.is_empty() {
        return Err(conflicts);
    }

    let mut place = a.place.clone();
    for (name, p) in b.place.clone() {
        // Fused port place: keep a's declaration (capacity may come from b).
        if let Some(pa) = place.get_mut(&name) {
            if pa.capacity.is_none() {
                pa.capacity = p.capacity;
            }
        } else {
            place.insert(name, p);
        }
    }
    let mut transition = a.transition.clone();
    transition.extend(b.transition.clone());
    let mut port: BTreeMap<String, PortDecl> = a.port.clone();
    port.extend(b.port.clone());

    let mut terminal = a.net.terminal.clone();
    for t in b.net.terminal.clone() {
        if !terminal.contains(&t) {
            terminal.push(t);
        }
    }
    let mut initial = a.net.initial.clone();
    initial.extend(b.net.initial.clone());

    Ok(NetDoc {
        net: crate::model::NetMeta {
            name: format!("{}+{}", a.net.name, b.net.name),
            version: a.net.version.clone(),
            terminal,
            initial,
        },
        place,
        transition,
        port,
    })
}
