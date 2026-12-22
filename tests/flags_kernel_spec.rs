//! Scenario coverage for the split kernel-net-behavior requirements:
//! class mapping, merge compatibility and glue shape, replay mismatch
//! catalogue, lenient logs, usage-error exit codes, output-mode selection.

mod common;

use common::cli::{Fixture, heaven, sandbox, write_net};
use common::nets;
use heaven::checks::{FindingKind, finding_exit};
use heaven::merge;
use heaven::replay::{self, ReplayEvent};
use predicates::str::contains;

/// One declared port, as TOML inline-table contents.
fn port_net(spec: (&str, &str)) -> String {
    format!(
        "[net]\nname = \"{}\"\n\n[place.p]\nport = {{ {} }}\n",
        spec.0, spec.1
    )
}

fn glue_ok(a: &str, b: &str) -> bool {
    let da = common::parse(&port_net(("a", a)));
    let db = common::parse(&port_net(("b", b)));
    merge::merge(&da, &db).is_ok()
}

#[test]
fn kinds_map_to_classes() {
    let violations = [
        FindingKind::Deadlock,
        FindingKind::GateViolation,
        FindingKind::ForgedEvidence,
        FindingKind::ReplayMismatch,
        FindingKind::MergeConflict,
    ];
    let classes: Vec<i32> = violations.iter().map(|k| k.class()).collect();
    assert_eq!(classes, [3, 3, 3, 3, 3], "violations are class 3");
    assert_eq!(FindingKind::DanglingArc.class(), 4, "malformed is class 4");
    assert_eq!(
        FindingKind::UnreachableTerminal.class(),
        6,
        "hypothesis is class 6"
    );
}

/// (a port spec, b port spec, glues?) rows.
const COMPAT: [(&str, &str, bool); 10] = [
    ("role = \"out\"", "role = \"in\"", true),
    ("role = \"in\"", "role = \"out\"", true),
    ("role = \"io\"", "role = \"in\"", true),
    ("role = \"out\"", "role = \"io\"", true),
    ("role = \"io\"", "role = \"io\"", true),
    ("role = \"out\"", "role = \"out\"", false),
    ("role = \"in\"", "role = \"in\"", false),
    ("role = \"out\", capacity = 2", "role = \"in\"", true),
    (
        "role = \"out\", capacity = 2",
        "role = \"in\", capacity = 2",
        true,
    ),
    (
        "role = \"out\", capacity = 1",
        "role = \"in\", capacity = 2",
        false,
    ),
];

#[test]
fn compatibility_rules() {
    let got: Vec<bool> = COMPAT.iter().map(|r| glue_ok(r.0, r.1)).collect();
    let want: Vec<bool> = COMPAT.iter().map(|r| r.2).collect();
    assert_eq!(got, want, "role and capacity compatibility table");
}

const GLUE_A: &str = r#"
[net]
name = "left"
version = "1.0.0"
terminal = ["x", "shared"]

[net.initial]
p = 1
x = 1

[place.x]
[place.shared]
[place.p]
port = { role = "out" }
"#;

const GLUE_B: &str = r#"
[net]
name = "right"
version = "2.0.0"
terminal = ["shared", "y"]

[net.initial]
p = 4
y = 2

[place.y]
[place.p]
capacity = 3
port = { role = "in" }
"#;

#[test]
fn successful_glue_shape() {
    let glued = common::expect_some(
        merge::merge(&common::parse(GLUE_A), &common::parse(GLUE_B)).ok(),
        "compatible ports glue",
    );
    assert_eq!(glued.net.name, "left+right");
    assert_eq!(glued.net.version, "1.0.0", "a's version");
    assert_eq!(glued.place["p"].capacity, Some(3), "capacity backfilled");
    assert_eq!(
        glued.net.terminal,
        ["x", "shared", "y"],
        "terminals unioned"
    );
    let initial: Vec<(&str, usize)> = glued
        .net
        .initial
        .iter()
        .map(|(k, v)| (k.as_str(), *v))
        .collect();
    assert_eq!(
        initial,
        [("p", 4), ("x", 1), ("y", 2)],
        "b wins shared keys"
    );
}

/// An event spec: transition, exit, actor.
type Spec<'a> = (&'a str, Option<i64>, Option<&'a str>);

fn mismatch_kinds(net: &str, spec: Spec) -> Vec<FindingKind> {
    let event = ReplayEvent {
        transition: spec.0.into(),
        exit: spec.1,
        actor: spec.2.map(String::from),
    };
    let findings = replay::replay(&common::parse(net), &[event]);
    findings.iter().map(|f| f.kind).collect()
}

#[test]
fn mismatch_catalogue() {
    let mismatch = vec![FindingKind::ReplayMismatch];
    let cases: [(&str, Spec); 7] = [
        (nets::CLEAN, ("nope", Some(0), None)),
        (nets::CLEAN, ("go", None, None)),
        (nets::CLEAN, ("go", Some(1), None)),
        (nets::CLEAN, ("finish", Some(0), None)),
        (nets::SEM_REVIEW, ("approve", None, None)),
        (nets::SEM_REVIEW, ("approve", None, Some("author"))),
        (nets::SEM_REVIEW, ("approve", None, Some("human-reviewer"))),
    ];
    let got: Vec<Vec<FindingKind>> = cases.iter().map(|c| mismatch_kinds(c.0, c.1)).collect();
    let mut want = vec![mismatch; 6];
    want.push(vec![]);
    assert_eq!(got, want, "only the vouched sem event conforms");
}

#[test]
fn gate_violations_are_reported_per_event() {
    let doc = common::parse(include_str!("fixtures/nets/gated.toml"));
    let bypass = ReplayEvent {
        transition: "bypass".into(),
        exit: Some(0),
        actor: None,
    };
    let findings = replay::replay(&doc, &[bypass.clone(), bypass]);
    let gates = findings
        .iter()
        .filter(|f| f.kind == FindingKind::GateViolation)
        .count();
    assert_eq!(gates, 2, "one gate violation per event: {findings:?}");
    assert_eq!(finding_exit(&findings), 3);
}

fn replay_code(log_body: &str) -> i32 {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let log = write_net(
        &sb,
        Fixture {
            name: "log.jsonl",
            content: log_body,
        },
    );
    let out = heaven().arg("--json").args(["replay", &net, &log]).output();
    common::expect_some(out.ok(), "heaven runs")
        .status
        .code()
        .unwrap_or(-1)
}

#[test]
fn log_lines_are_lenient() {
    let lenient = "{\"transition\":\"go\",\"exit\":0,\"extra\":[1,2]}\n\n  \n\
                   {\"transition\":\"finish\",\"exit\":0,\"actor\":\"x\",\"note\":\"n\"}\n";
    assert_eq!(replay_code(lenient), 0, "unknown fields and blanks ignored");
}

#[test]
fn usage_errors_exit_2() {
    let malformed = "{\"transition\":\"go\",\"exit\":0}\nnot json\n";
    assert_eq!(replay_code(malformed), 2, "malformed log line");
    let out = heaven()
        .arg("--json")
        .args(["check", "/nonexistent/net.toml"])
        .assert()
        .code(2);
    out.stdout(contains("\"ok\":false"));
}

#[test]
fn output_mode_selection() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "ok.toml",
            content: nets::CLEAN,
        },
    );
    let human = heaven()
        .arg("--human")
        .args(["check", &net])
        .assert()
        .success();
    let text = String::from_utf8_lossy(&human.get_output().stdout).into_owned();
    assert!(
        !text.starts_with('{'),
        "--human overrides piped JSON autodetect: {text}"
    );
    let version = heaven().args(["--version", "--json"]).assert().success();
    version.stdout(contains("\"ok\":true"));
    let err = heaven()
        .args(["--json", "check", "/nonexistent/net.toml"])
        .assert()
        .failure();
    err.stdout(contains("\"ok\":false"));
}
