//! Scenario coverage for the net-document parse scenarios of
//! kernel-net-behavior: header defaults and kind-conditioned cell checks.

use heaven::model::NetDoc;

const HEADER_ONLY: &str = "[net]\nname = \"n\"\n";
const NO_NAME: &str = "[net]\nversion = \"1\"\n";

fn parse_error(text: &str) -> String {
    match NetDoc::parse(text) {
        Ok(_) => String::new(),
        Err(e) => e.to_string(),
    }
}

fn transition_net(cells: &str) -> String {
    format!(
        "[net]\nname = \"n\"\n\n[place.a]\n[place.b]\n\n[transition.t]\nin = [\"a\"]\nout = [\"b\"]\n{cells}"
    )
}

#[test]
fn header_cells_default() {
    let parsed = NetDoc::parse(HEADER_ONLY).map(|d| (d.net.version, d.net.terminal, d.net.initial));
    let (version, terminal, initial) = parsed.unwrap_or_default();
    assert_eq!(version, "0.1.0", "version defaults to 0.1.0");
    assert!(terminal.is_empty(), "terminal defaults empty");
    assert!(initial.is_empty(), "initial defaults empty");
}

#[test]
fn header_requires_name() {
    assert!(!parse_error(NO_NAME).is_empty(), "name is required");
}

/// (cells, fragment the error must carry) rows.
const BAD_CELLS: [(&str, &str); 3] = [
    ("kind = \"sem\"\n", "`t`"),
    ("kind = \"prob\"\np = 1.5\n", "`t`"),
    ("kind = \"prob\"\np = -0.1\n", "`t`"),
];

#[test]
fn sem_and_prob_cells_are_validated() {
    for (cells, fragment) in BAD_CELLS {
        let message = parse_error(&transition_net(cells));
        assert!(message.contains(fragment), "{cells}: {message}");
    }
}
