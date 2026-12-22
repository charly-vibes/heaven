//! Property: gluing place- and transition-disjoint nets preserves each part's
//! findings, whichever side seeds explicitly and whichever order they glue in.
//! Guards the merge seeding and protection contract (fix-merge-provenance).

use heaven::merge::merge;
use heaven::model::NetDoc;
use proptest::prelude::*;
use std::collections::BTreeSet;

// ------------------------------------------------- disjoint-glue provenance

/// A terminal-less det chain `{pfx}0 -> ... -> {pfx}n`; `forged` makes the
/// first step a `sem` transition into an evidence place (static finding),
/// `explicit` seeds it through `[net.initial]` rather than auto-seeding.
fn chain_net(spec: (&str, usize, bool, bool)) -> NetDoc {
    let (pfx, len, forged, explicit) = spec;
    let initial = if explicit {
        format!("[net.initial]\n{pfx}0 = 1\n")
    } else {
        String::new()
    };
    let places: String = (0..=len)
        .map(|i| {
            let ev = if forged && i == 1 {
                "evidence = true\n"
            } else {
                ""
            };
            format!("[place.{pfx}{i}]\n{ev}")
        })
        .collect();
    let steps: String = (0..len)
        .map(|i| {
            let kind = if forged && i == 0 {
                "kind = \"sem\"\njudges = [\"human\"]\n"
            } else {
                "kind = \"det\"\nexpect_exit = 0\n"
            };
            format!(
                "[transition.{pfx}t{i}]\n{kind}in = [\"{pfx}{i}\"]\nout = [\"{pfx}{}\"]\n",
                i + 1
            )
        })
        .collect();
    let text = format!("[net]\nname = \"{pfx}\"\n{initial}{places}{steps}");
    NetDoc::parse(&text).expect("generated chain parses")
}

fn finding_kinds(doc: &NetDoc) -> BTreeSet<String> {
    let report = heaven::reach::explore(doc, 100_000);
    heaven::checks::static_checks(doc)
        .iter()
        .chain(&report.findings)
        .map(|f| format!("{:?}", f.kind))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// disjoint glue preserves each part's findings, whichever side seeds
    /// explicitly and whichever order they are glued in.
    #[test]
    fn disjoint_glue_preserves_findings(
        (la, lb) in (1usize..4, 1usize..4),
        (fa, fb) in (any::<bool>(), any::<bool>()),
        (ea, eb) in (any::<bool>(), any::<bool>()),
    ) {
        let a = chain_net(("a", la, fa, ea));
        let b = chain_net(("b", lb, fb, eb));
        let want: BTreeSet<String> =
            finding_kinds(&a).union(&finding_kinds(&b)).cloned().collect();
        let ab = merge(&a, &b).expect("disjoint nets glue");
        let ba = merge(&b, &a).expect("disjoint nets glue");
        prop_assert_eq!(finding_kinds(&ab), want.clone());
        prop_assert_eq!(finding_kinds(&ba), want);
    }
}
