# Tasks: fix-diagram-rendering

## 1. Correspondence wiring

- [x] 1.1 Declare one contract flag per scenario under
      `.espectacular/changes/fix-diagram-rendering/kernel-net-behavior/`;
      verify `ah check --changes fix-diagram-rendering` lists them

## 2. DOT quoting (RED → GREEN)

- [x] 2.1 RED (`tests/diagram_render.rs`): a `tests-green` place renders as
      quoted `"tests-green"`, a name containing `"` is escaped, and a
      `dot -Tsvg` smoke test (skipped when `dot` is absent) exits 0; verify
      they fail at HEAD
- [x] 2.2 GREEN: quote and escape ids and labels in `render_dot` (D1);
      verify 2.1 and the existing diagram assertions in `cli_check` pass

## 3. Mermaid ids, labels, and evidence shape (RED → GREEN)

- [x] 3.1 RED: mermaid ids match `^[pt]\d+$`, labels carry the quoted name
      with no `$`, evidence places use `(((…)))` and ordinary places
      `((…))`; verify they fail at HEAD
- [x] 3.2 GREEN: generated ids and the shape fix in `render_mermaid` (D2);
      verify 3.1 passes; add a CHANGELOG line

## 4. Integration

- [x] 4.1 `just ci` passes

## Workflow follow-up

- Tracking: epic heaven-pn6.6. 1.1 + 2.x → heaven-pn6.6.1, 3.x →
  heaven-pn6.6.2, 4.1 + archive → heaven-pn6.6.3 (HITL).
- Archive after `spec-kernel-net-behavior`.
