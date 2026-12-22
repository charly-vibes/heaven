//! Kernel tests: complementary net merge through declared ports.
//! These encode the SkillNet contracts from the 2026-12-02 research
//! conversations (catitas 6b0fa3cb / 3c25ea53 / 6b0fa884 / 6b107020).

mod common;

use common::nets;
use heaven::checks::FindingKind;
use heaven::merge;

#[test]
fn merge_glues_through_declared_ports() {
    let a = common::parse(nets::REVIEW_OUT);
    let b = common::parse(nets::REVIEW_IN);
    let glued = common::expect_some(merge::merge(&a, &b).ok(), "port-declared seam glues");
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
    let a = common::parse(nets::REVIEW_OUT);
    let b = common::parse(nets::CLASHER);
    let err = common::expect_some(
        merge::merge(&a, &b).err(),
        "undeclared clash must be refused",
    );
    assert!(
        err.iter().any(|f| f.kind == FindingKind::MergeConflict),
        "conflicts carry MergeConflict findings"
    );
}

#[test]
fn merge_complementary_glue() {
    // out+in declared ports glue; the fused place keeps a's declaration
    // (capacity backfilled only when a leaves it unset).
    let a = common::parse(nets::MERGE_AUTHOR_CAP);
    let b = common::parse(nets::MERGE_REVIEWER_CAP);
    let glued = common::expect_some(merge::merge(&a, &b).ok(), "complementary ports glue");
    assert_eq!(glued.net.name, "author+reviewer");
    assert_eq!(glued.place.len(), 3, "the port place fuses");
    assert_eq!(
        glued.place["seam"].capacity,
        Some(3),
        "fused place keeps a's declaration"
    );
    assert_eq!(glued.net.terminal, vec!["fixed"], "terminals union");
}

#[test]
fn glued_output_has_no_port_table() {
    let a = common::parse(nets::REVIEW_OUT);
    let b = common::parse(nets::REVIEW_IN);
    let glued = common::expect_some(merge::merge(&a, &b).ok(), "port-declared seam glues");
    let text = common::expect_some(toml::to_string(&glued).ok(), "serialize glued net");
    assert!(
        !text.lines().any(|l| l.trim() == "[port]"),
        "no top-level [port] table: {text}"
    );
}
