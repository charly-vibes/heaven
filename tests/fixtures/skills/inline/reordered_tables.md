
## Requirements

| Kind      | Requirement                                                  | ID      |
|-----------|--------------------------------------------------------------|---------|
| evidence  | Evidence must come from an executable run.                   | REQ-001 |

## Places

| Initial | Evidence | ID    | Token type | Description |
|---------|----------|-------|------------|-------------|
| 1       | no       | done  | change-set | Work done   |

## Transitions

| Implements  | Step         | In   | Kind | ID  | Out  | Expect exit | p | Judges | Guard |
|-------------|--------------|------|------|-----|------|-------------|---|--------|-------|
| [[REQ-001]] | [[STEP-001]] | done | det  | end | done | 0           | — | —      | —     |

## Ports

| Description | Capacity | Role | ID   |
|-------------|----------|------|------|
| the seam    | —        | io   | done |

## Scenarios

| Verifies    | But | Then               | When        | Given       | ID      |
|-------------|-----|--------------------|-------------|-------------|---------|
| [[REQ-001]] | —   | evidence exists.   | run exits 0.| change done.| SCN-001 |

## Resources

| Description | Reference | Role   | ID       |
|-------------|-----------|--------|----------|
| the run     | —         | script | RES-test |

## Workflow

### [STEP-001] Run it
