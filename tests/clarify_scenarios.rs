//! Scenario tests for `clarify-check-outcomes` not covered elsewhere.

mod common;

use common::cli::{Fixture, heaven, sandbox, write_net};
use common::{expect_some, nets};

const CORPUS: [(&str, &str); 6] = [
    ("clean.toml", nets::CLEAN),
    ("deadlock.toml", nets::DEADLOCK),
    ("both.toml", nets::BOTH_CLASSES),
    ("growth.toml", nets::GROWTH),
    ("late.toml", nets::LATE_TERMINAL),
    ("gated.toml", nets::GATED),
];

/// Labels of every finding `heaven --json check` emits for one net.
fn labels_of(fixture: Fixture) -> Vec<String> {
    let sb = sandbox();
    let net = write_net(&sb, fixture);
    let out = heaven().arg("--json").args(["check", &net]).output();
    let out = expect_some(out.ok(), "heaven runs");
    let json: serde_json::Value = expect_some(
        serde_json::from_slice(&out.stdout).ok(),
        "stdout is a JSON envelope",
    );
    json["data"]["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|f| f["label"].to_string())
        .collect()
}

#[test]
fn every_corpus_finding_label_is_in_the_closed_vocabulary() {
    let allowed = ["\"proved\"", "\"hypothesis\"", "\"unknown\""];
    let labels: Vec<String> = CORPUS
        .iter()
        .flat_map(|(name, content)| labels_of(Fixture { name, content }))
        .collect();
    let stray: Vec<&String> = labels
        .iter()
        .filter(|l| !allowed.contains(&l.as_str()))
        .collect();
    assert!(!labels.is_empty(), "corpus yields findings");
    assert!(stray.is_empty(), "labels outside vocabulary: {stray:?}");
}
