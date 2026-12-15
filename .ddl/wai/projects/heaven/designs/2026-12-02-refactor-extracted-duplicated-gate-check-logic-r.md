---
tags: [pipeline-run:tdd-ro5-2026-12-02-heaven-skillnet-cli-model-check-and-enforce-agent-skills-as-petri-nets, pipeline-step:refactor]
---

REFACTOR: extracted duplicated gate-check logic (reach::explore + replay::replay both iterated t.to checking requires_prior) into checks::violated_gates returning (place, prior) pairs; callers keep their own witness formatting (path vs event context). No behavior change; tests stayed green (25/25), clippy -D warnings clean.
