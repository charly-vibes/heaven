//! End-to-end tests of `heaven gate`.
//!
//! Purpose: pin the decision, exit code, and reason for one event against a
//! net and a log.
//! Responsibilities: one test per scenario of the gate-command spec, plus the
//! input errors the command must refuse.
//! Rationale: harnesses act on the exit code and the JSON, so every case runs
//! the binary.

mod common;

use common::cli::{Fixture, heaven, sandbox, write_log, write_net};
use common::nets;
use serde_json::{Value, json};

/// A resolved step after one whose remote outcome is declared unknown.
const SEND_THEN_VERIFY: &str = r#"
[net]
name = "send"
terminal = ["verified"]

[place.draft]
[place.sent]
[place.verified]

[transition.send]
kind = "det"
expect_exit = 124
outcome = "unknown"
in = ["draft"]
out = ["sent"]

[transition.verify]
kind = "det"
expect_exit = 0
in = ["sent"]
out = ["verified"]
"#;

const GO: &str = r#"{"transition":"go","exit":0}"#;

/// One run: a net, the log so far, and the text on stdin.
struct Case<'a> {
    net: &'a str,
    log: &'a [&'a str],
    event: &'a str,
}

struct Answer {
    code: Option<i32>,
    data: Value,
    log_unchanged: bool,
}

impl Answer {
    /// Exit code and decision together, so a mismatch shows both.
    fn verdict(&self) -> (Option<i32>, &str) {
        (self.code, self.data["decision"].as_str().unwrap_or("none"))
    }

    fn reason(&self) -> &str {
        self.data["reason"].as_str().unwrap_or_default()
    }
}

fn gate(phase: &str, case: &Case) -> Answer {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "net.toml",
            content: case.net,
        },
    );
    let lines: Vec<String> = case.log.iter().map(ToString::to_string).collect();
    let log = write_log(&sb, &lines);
    let before = std::fs::read(&log).ok();
    let run = heaven()
        .args(["--json", "gate", &net, &log, "--phase", phase])
        .write_stdin(case.event)
        .assert();
    let output = run.get_output();
    let envelope: Value = serde_json::from_slice(&output.stdout).unwrap_or_default();
    Answer {
        code: output.status.code(),
        data: envelope["data"].clone(),
        log_unchanged: before.is_some() && before == std::fs::read(&log).ok(),
    }
}

#[test]
fn pre_allows_an_enabled_det_step() {
    let answer = gate(
        "pre",
        &Case {
            net: nets::CLEAN,
            log: &[GO],
            event: r#"{"transition":"finish"}"#,
        },
    );
    assert_eq!(answer.code, Some(0));
    assert_eq!(
        answer.data,
        json!({
            "decision": "allow",
            "reason": null,
            "judges": [],
            "phase": "pre",
            "transition": "finish",
            "events": 1,
        })
    );
    assert!(answer.log_unchanged);
}

#[test]
fn pre_denies_a_skipped_step() {
    let no_token = gate(
        "pre",
        &Case {
            net: nets::CLEAN,
            log: &[],
            event: r#"{"transition":"finish"}"#,
        },
    );
    let no_prior = gate(
        "pre",
        &Case {
            net: nets::GATED,
            log: &[],
            event: r#"{"transition":"bypass"}"#,
        },
    );
    assert_eq!(no_token.verdict(), (Some(3), "deny"));
    assert_eq!(
        no_token.reason(),
        "`finish` is not enabled (no token in b)",
        "the proposed event has no log line to cite"
    );
    assert_eq!(no_prior.verdict(), (Some(3), "deny"));
    assert!(no_prior.reason().contains("without prior `prior`"));
}

#[test]
fn pre_asks_for_a_judge() {
    let answer = gate(
        "pre",
        &Case {
            net: nets::SEM_REVIEW,
            log: &[],
            event: r#"{"transition":"approve"}"#,
        },
    );
    assert_eq!(
        (answer.verdict(), &answer.data["judges"]),
        ((Some(5), "needs-judge"), &json!(["human-reviewer"]))
    );
}

#[test]
fn post_refuses_a_wrong_exit_code() {
    let verdict_on = |event| {
        let case = Case {
            net: nets::CLEAN,
            log: &[],
            event,
        };
        let answer = gate("post", &case);
        (answer.code, answer.reason().to_string())
    };
    let (wrong_code, wrong_reason) = verdict_on(r#"{"transition":"go","exit":1}"#);
    let (absent_code, absent_reason) = verdict_on(r#"{"transition":"go"}"#);
    assert_eq!((wrong_code, absent_code), (Some(3), Some(3)));
    assert!(wrong_reason.contains("Some(1)"), "{wrong_reason}");
    assert!(absent_reason.contains("None"), "{absent_reason}");
}

#[test]
fn post_refuses_an_undeclared_judge() {
    let answer = gate(
        "post",
        &Case {
            net: nets::SEM_REVIEW,
            log: &[],
            event: r#"{"transition":"approve","actor":"author"}"#,
        },
    );
    assert_eq!(answer.verdict(), (Some(3), "deny"));
    assert!(answer.reason().contains("`author`"), "{}", answer.reason());
}

#[test]
fn post_allows_a_conforming_event() {
    let det = Case {
        net: nets::CLEAN,
        log: &[],
        event: GO,
    };
    let sem = Case {
        net: nets::SEM_REVIEW,
        log: &[],
        event: r#"{"transition":"approve","actor":"human-reviewer"}"#,
    };
    assert_eq!(gate("post", &det).verdict(), (Some(0), "allow"));
    assert_eq!(gate("post", &sem).verdict(), (Some(0), "allow"));
}

#[test]
fn a_contradictory_log_halts_the_gate() {
    // The blank line makes the physical line (3) differ from the event's
    // position (2).
    let case = Case {
        net: nets::CLEAN,
        log: &[GO, "", r#"{"transition":"finish","exit":1}"#],
        event: GO,
    };
    let (pre, post) = (gate("pre", &case), gate("post", &case));
    assert_eq!(pre.verdict(), (Some(3), "halted"));
    assert_eq!(post.verdict(), (Some(3), "halted"));
    assert!(pre.reason().starts_with("log line 3: "), "{}", pre.reason());
}

#[test]
fn a_net_that_fails_static_checks_halts_the_gate() {
    let answer = gate(
        "pre",
        &Case {
            net: nets::FORGED_EVIDENCE,
            log: &[],
            event: r#"{"transition":"claim"}"#,
        },
    );
    assert_eq!(answer.verdict(), (Some(3), "halted"));
    assert!(answer.reason().contains("evidence place `done`"));
}

#[test]
fn an_unresolved_outcome_does_not_halt_the_gate() {
    let sent = r#"{"transition":"send","exit":124}"#;
    let pre = |event| {
        let case = Case {
            net: SEND_THEN_VERIFY,
            log: &[sent],
            event,
        };
        gate("pre", &case)
    };
    assert_eq!(
        pre(r#"{"transition":"verify"}"#).verdict(),
        (Some(0), "allow")
    );
    assert_eq!(
        pre(r#"{"transition":"send"}"#).verdict(),
        (Some(3), "deny"),
        "the first send consumed the draft"
    );
}

#[test]
fn an_unknown_transition_is_denied() {
    let case = Case {
        net: nets::CLEAN,
        log: &[],
        event: r#"{"transition":"nope"}"#,
    };
    let (pre, post) = (gate("pre", &case), gate("post", &case));
    assert_eq!(pre.verdict(), (Some(3), "deny"));
    assert_eq!(post.verdict(), (Some(3), "deny"));
    assert_eq!(pre.reason(), "unknown transition `nope`");
}

#[test]
fn malformed_stdin_exits_two() {
    let case = Case {
        net: nets::CLEAN,
        log: &[],
        event: "{not json",
    };
    assert_eq!(gate("pre", &case).verdict(), (Some(2), "none"));
}

#[test]
fn a_missing_log_exits_two() {
    let sb = sandbox();
    let net = write_net(
        &sb,
        Fixture {
            name: "net.toml",
            content: nets::CLEAN,
        },
    );
    let absent = sb.path().join("absent.jsonl");
    let run = heaven()
        .args(["gate", &net, "--phase", "pre"])
        .arg(&absent)
        .write_stdin(GO)
        .assert();
    assert_eq!(run.get_output().status.code(), Some(2));
    assert!(!absent.exists());
}
