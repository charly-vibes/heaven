# Reference example — the heaven skill format

This is the v1 format applied to the verification-before-completion skill
(the kernel's worked example). This file is the format's living
documentation: every rule in `specs/skill-format/spec.md` is visible
here. The frontmatter block sits after this note for readability; a
real SKILL.md carries it at byte 0.

---
id: verification-before-completion
kind: skill
version: 0.1.0
statement: "THE skill SHALL mark work verified only after an executable verification run has produced evidence and a declared judge has vouched for the claim."
---

# Verification before completion

Never report success without evidence; never let the agent vouch for
itself.

## Requirements

| ID         | Requirement                                                              | Kind             |
|------------|--------------------------------------------------------------------------|------------------|
| REQ-001    | Verification evidence must come from an executable test run.             | evidence         |
| REQ-002    | A completion claim must be vouched by a declared judge, never the agent. | safety           |
| REQ-003    | The final report must distinguish verified from self-claimed work.       | reporting        |

## Places

| ID           | Token type        | Initial | Evidence | Description                          |
|--------------|-------------------|--------:|----------|--------------------------------------|
| implemented  | change-set        | 1       | no       | Work implemented, unverified         |
| tests-green  | verification-evidence | 0   | **yes**  | Executable run passed                |
| self-claim   | claim             | 0       | no       | Completion claimed                   |
| verified     | verified-change   | 0       | no       | Judge-vouched completion             |

## Transitions

| ID          | Kind | In           | Out         | Expect exit | p   | Judges                      | Guard        | Step                    | Implements    |
|-------------|------|--------------|-------------|------------:|----:|-----------------------------|--------------|-------------------------|---------------|
| run-tests   | det  | implemented  | tests-green | 0           | —   | —                           | —            | [[STEP-001]]            | [[REQ-001]]   |
| claim-done  | sem  | tests-green  | self-claim  | —           | —   | human, independent-evaluator | [[REQ-002]] | [[STEP-002]]            | [[REQ-002]]   |
| sign-off    | det  | self-claim   | verified    | 0           | —   | —                           | —            | [[STEP-003]]            | [[REQ-003]]   |

## Ports

| ID     | Role | Capacity | Description                     |
|--------|------|---------:|---------------------------------|
| implemented | io | —      | change-sets arrive from upstream skills |

## Scenarios

| ID       | Given                                | When                        | Then                                    | But                          | Verifies    |
|----------|--------------------------------------|-----------------------------|-----------------------------------------|------------------------------|-------------|
| SCN-001  | A change-set is implemented.         | The test run exits 0.       | tests-green evidence exists.            | —                            | [[REQ-001]] |
| SCN-002  | tests-green evidence exists.         | The agent claims done.      | A judge must vouch before sign-off.     | The agent cannot self-approve. | [[REQ-002]] |
| SCN-003  | No test run has executed.            | A completion report is due. | The report marks work unverified.       | —                            | [[REQ-003]] |

## Resources

| ID          | Role   | Reference              | Description                        |
|-------------|--------|------------------------|------------------------------------|
| RES-test    | script | `tests/run.sh`         | The executable verification run    |
| RES-report  | source | `#report-template`     | Report section below               |

```sh
# tests/run.sh — referenced by [[RES-test]]
cargo test
```

## Workflow

### [STEP-001] Run the verification suite

Execute `tests/run.sh`; evidence exists only when it exits 0.

### [STEP-002] Claim completion

Assert done, naming a declared judge who reviews the evidence.

### [STEP-003] Record the sign-off

Emit the verified artifact only after judge vouching.

<a id="report-template"></a>
`#report-template`: the final report states `verified` only for sign-off
work and `self-claimed` otherwise — prose obligation, not mechanical.
