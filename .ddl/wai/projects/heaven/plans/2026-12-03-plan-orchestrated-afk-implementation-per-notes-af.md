---
tags: [pipeline-run:tdd-ro5-2026-12-03-heaven-afk-orchestration, pipeline-step:plan]
---

PLAN: orchestrated AFK implementation per notes/afk-implementation-plan.org. Desired behavior: all 19 AFK/design tickets implemented with gates green. Out of scope: heaven-lnm (HITL+network), frozen kernel v0.1 semantics changes, heaven-mcp proposal. Test cases: 22 kernel contract flags (tests named per .espectacular TOML flags), fixture manifest oracle, corpus checksums, PBT laws. Narrow test command: cargo test. Full verification: just ci + ah check --changes spec-kernel-net-behavior --run-tests + spk lint openspec/specs openspec/changes + openspec validate --strict. Files: src/ (frozen), tests/, tests/fixtures/{skills,vendor,register,contracts}/, .espectacular/config.toml, Cargo.toml dev-deps, versions.ddl.toml
