//! Kernel tests: model, static checks, reachability, diagram, replay, merge.
//! These encode the SkillNet contracts from the 2026-12-02 research
//! conversations (catitas 6b0fa3cb / 3c25ea53 / 6b0fa884 / 6b107020).

use heaven::checks::{FindingKind, Label, finding_exit, static_checks};
use heaven::model::NetDoc;
use heaven::reach::Outcome;
use heaven::replay::ReplayEvent;
use heaven::{diagram, merge, reach, replay};

const CLEAN_NET: &str = r#"
[net]
name = "ok"
version = "0.1.0"
terminal = ["done"]

[place.a]
[place.b]
[place.done]
evidence = true

[transition.go]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["b"]

[transition.finish]
kind = "det"
expect_exit = 0
in = ["b"]
out = ["done"]
"#;

const DEADLOCK_NET: &str = r#"
[net]
name = "stuck"
terminal = []

[place.x]
[place.y]

[transition.stuck]
kind = "det"
expect_exit = 0
in = ["x"]
out = ["y"]
"#;

const FORGED_EVIDENCE_NET: &str = r#"
[net]
name = "forger"
terminal = ["done"]

[place.a]
[place.done]
evidence = true

[transition.claim]
kind = "sem"
judges = ["human-reviewer"]
in = ["a"]
out = ["done"]
"#;

const GATED_NET: &str = r#"
[net]
name = "gated"
terminal = ["done"]

[net.initial]
a = 2

[place.a]
[place.prior]
[place.gated]
gate = { requires_prior = "prior" }
[place.done]

[transition.get_prior]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["prior"]

[transition.bypass]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["gated"]

[transition.finish]
kind = "det"
expect_exit = 0
in = ["gated"]
out = ["done"]
"#;

const GROWTH_NET: &str = r#"
[net]
name = "growth"
terminal = []

[net.initial]
a = 1

[place.a]
[place.b]

[transition.gen]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["a", "b"]
"#;

// === Slice 1: model + strict parse ===

#[test]
fn parse_valid_minimal_net() {
    let doc = NetDoc::parse(CLEAN_NET).expect("clean net parses");
    assert_eq!(doc.net.name, "ok");
    assert_eq!(doc.place.len(), 3);
    assert_eq!(doc.transition.len(), 2);
    assert!(doc.place["done"].evidence);
    assert_eq!(doc.transition["go"].from, vec!["a"]);
    assert_eq!(doc.transition["go"].to, vec!["b"]);
    // source places = no incoming arcs
    assert_eq!(doc.source_places(), vec!["a"]);
}

#[test]
fn parse_rejects_unknown_field() {
    let bad = r#"
[net]
name = "bad"
terminal = []

[place.a]
surprise = true
"#;
    assert!(
        NetDoc::parse(bad).is_err(),
        "unknown fields must be rejected"
    );
}

#[test]
fn parse_kind_invariants() {
    let det_no_exit = r#"
[net]
name = "d"
[place.a]
[transition.t]
kind = "det"
in = ["a"]
"#;
    assert!(
        NetDoc::parse(det_no_exit).is_err(),
        "det requires expect_exit"
    );

    let sem_no_judges = r#"
[net]
name = "s"
[place.a]
[transition.t]
kind = "sem"
in = ["a"]
"#;
    assert!(NetDoc::parse(sem_no_judges).is_err(), "sem requires judges");

    let prob_no_p = r#"
[net]
name = "p"
[place.a]
[transition.t]
kind = "prob"
in = ["a"]
"#;
    assert!(NetDoc::parse(prob_no_p).is_err(), "prob requires p");

    let prob_bad_p = r#"
[net]
name = "p2"
[place.a]
[transition.t]
kind = "prob"
p = 1.5
in = ["a"]
"#;
    assert!(
        NetDoc::parse(prob_bad_p).is_err(),
        "prob p must be within [0,1]"
    );
}

// === Slice 2: static checks ===

#[test]
fn dangling_arc_is_malformed_finding() {
    let doc = NetDoc::parse(
        r#"
[net]
name = "dangling"
[place.a]
[transition.t]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["ghost"]
"#,
    )
    .expect("parses; dangling refs are findings, not parse errors");

    let findings = static_checks(&doc);
    assert!(
        findings.iter().any(|f| f.kind == FindingKind::DanglingArc),
        "dangling arc must be reported: {findings:?}"
    );
    assert_eq!(finding_exit(&findings), 4);
}

#[test]
fn forged_evidence_violation_with_witness() {
    let doc = NetDoc::parse(FORGED_EVIDENCE_NET).expect("parses");
    let findings = static_checks(&doc);
    let forged: Vec<_> = findings
        .iter()
        .filter(|f| f.kind == FindingKind::ForgedEvidence)
        .collect();
    assert_eq!(forged.len(), 1);
    assert_eq!(forged[0].label, Label::Proved);
    assert!(
        forged[0].witness.contains("claim"),
        "witness must name the offending transition"
    );
    assert_eq!(finding_exit(&findings), 3);
}

#[test]
fn clean_net_has_no_static_findings() {
    let doc = NetDoc::parse(CLEAN_NET).expect("parses");
    assert_eq!(static_checks(&doc), vec![], "clean net: no findings");
}

// === Slice 3: bounded reachability ===

#[test]
fn clean_net_explores_exhausted_and_clean() {
    let doc = NetDoc::parse(CLEAN_NET).expect("parses");
    let report = reach::explore(&doc, 10_000);
    assert_eq!(report.outcome, Outcome::Exhausted);
    assert_eq!(report.findings, vec![]);
    assert!(
        report.states >= 3,
        "a->b->done plus initial: got {}",
        report.states
    );
    assert_eq!(finding_exit(&report.findings), 0);
}

#[test]
fn deadlock_proved_with_witness() {
    let doc = NetDoc::parse(DEADLOCK_NET).expect("parses");
    let report = reach::explore(&doc, 10_000);
    let dead: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::Deadlock)
        .collect();
    assert_eq!(
        dead.len(),
        1,
        "deadlock must be found: {:?}",
        report.findings
    );
    assert_eq!(dead[0].label, Label::Proved);
    assert!(
        dead[0].witness.contains("stuck"),
        "witness names the firing path"
    );
    assert_eq!(finding_exit(&report.findings), 3);
}

#[test]
fn gate_violation_found_on_bypass_path() {
    let doc = NetDoc::parse(GATED_NET).expect("parses");
    let report = reach::explore(&doc, 10_000);
    let gates: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.kind == FindingKind::GateViolation)
        .collect();
    assert!(
        !gates.is_empty(),
        "bypass path must violate the gate: {:?}",
        report.findings
    );
    assert_eq!(
        gates.len(),
        1,
        "gate violation deduped per transition+place"
    );
}

#[test]
fn gate_violation_visible_on_every_reaching_path() {
    // RO5U-H1 regression: the same marking {b} reached with the prior present
    // (short path) must not hide the violation on the longer prior-free path.
    // Old dedup keyed on marking alone and skipped the second arrival.
    let doc = NetDoc::parse(
        r#"
[net]
name = "splitpath"
terminal = ["gated"]

[net.initial]
a = 1

[place.a]
[place.prior]
[place.c]
[place.c2]
[place.b]
[place.gated]
gate = { requires_prior = "prior" }

[transition.a_earn]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["a", "prior"]

[transition.b_move]
kind = "det"
expect_exit = 0
in = ["a", "prior"]
out = ["b"]

[transition.c_step]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["c"]

[transition.d_step]
kind = "det"
expect_exit = 0
in = ["c"]
out = ["c2"]

[transition.e_step]
kind = "det"
expect_exit = 0
in = ["c2"]
out = ["b"]

[transition.violate]
kind = "det"
expect_exit = 0
in = ["b"]
out = ["gated"]
"#,
    )
    .expect("parses");
    let report = reach::explore(&doc, 10_000);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::GateViolation),
        "prior-free arrival at the same marking must still be explored: {:?}",
        report.findings
    );
}

#[test]
fn budget_exhaustion_is_honest_unknown() {
    // Growth net explores 9 states (b=0..8 under the token ceiling); a budget
    // of 5 must stop early and claim nothing.
    let doc = NetDoc::parse(GROWTH_NET).expect("parses");
    let report = reach::explore(&doc, 5);
    assert_eq!(report.outcome, Outcome::BudgetHit);
    assert_eq!(
        report.findings,
        vec![],
        "no findings may be claimed on UNKNOWN"
    );
}

// === Slice 4: diagram ===

#[test]
fn dot_render_shapes() {
    let doc = NetDoc::parse(CLEAN_NET).expect("parses");
    let dot = diagram::render_dot(&doc);
    assert!(dot.contains("digraph"), "DOT digraph header");
    assert!(dot.contains("circle"), "places render as circles");
    assert!(
        dot.contains("doublecircle"),
        "evidence places render as doublecircle"
    );
    assert!(dot.contains("box"), "transitions render as boxes");
}

// === Slice 5: replay ===

fn clean_doc() -> NetDoc {
    NetDoc::parse(CLEAN_NET).expect("clean net parses")
}

#[test]
fn replay_valid_log_passes() {
    let doc = clean_doc();
    let log = vec![
        ReplayEvent {
            transition: "go".into(),
            exit: Some(0),
            actor: None,
        },
        ReplayEvent {
            transition: "finish".into(),
            exit: Some(0),
            actor: None,
        },
    ];
    assert_eq!(replay::replay(&doc, &log), vec![], "valid log conforms");
}

#[test]
fn replay_refuses_forged_completion() {
    let doc = clean_doc();
    // claiming done without the verification run
    let log = vec![ReplayEvent {
        transition: "finish".into(),
        exit: Some(0),
        actor: None,
    }];
    let findings = replay::replay(&doc, &log);
    assert!(
        findings
            .iter()
            .any(|f| f.kind == FindingKind::ReplayMismatch),
        "firing finish with no token in b must be refused"
    );
    assert_eq!(finding_exit(&findings), 3);
}

#[test]
fn replay_det_requires_matching_exit() {
    let doc = clean_doc();
    let log = vec![ReplayEvent {
        transition: "go".into(),
        exit: Some(1),
        actor: None,
    }];
    let findings = replay::replay(&doc, &log);
    assert!(
        findings
            .iter()
            .any(|f| f.kind == FindingKind::ReplayMismatch),
        "det exit mismatch must be refused"
    );
}

// === Slice 6: merge ===

const REVIEW_OUT: &str = r#"
[net]
name = "author"
terminal = []

[place.a]
[place.review_finding]
port = { role = "out" }

[transition.submit]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["review_finding"]
"#;

const REVIEW_IN: &str = r#"
[net]
name = "reviewer"
terminal = []

[place.review_finding]
port = { role = "in" }
[place.fixed]

[transition.fix]
kind = "det"
expect_exit = 0
in = ["review_finding"]
out = ["fixed"]
"#;

#[test]
fn merge_glues_through_declared_ports() {
    let a = NetDoc::parse(REVIEW_OUT).expect("parses");
    let b = NetDoc::parse(REVIEW_IN).expect("parses");
    let glued = merge::merge(&a, &b).expect("port-declared seam glues");
    assert_eq!(
        glued.place.len(),
        3,
        "shared port fuses: a, review_finding, fixed"
    );
    assert_eq!(glued.transition.len(), 2);
    assert_eq!(glued.net.name, "author+reviewer");
}

#[test]
fn merge_refuses_undeclared_name_clash() {
    let a = NetDoc::parse(REVIEW_OUT).expect("parses");
    let clash = r#"
[net]
name = "clasher"
[place.a]
[place.b]

[transition.t]
kind = "det"
expect_exit = 0
in = ["a"]
out = ["b"]
"#;
    let b = NetDoc::parse(clash).expect("parses");
    let err = merge::merge(&a, &b).expect_err("undeclared clash must be refused");
    assert!(
        err.iter().any(|f| f.kind == FindingKind::MergeConflict),
        "conflicts carry MergeConflict findings"
    );
}
