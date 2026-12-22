# doctor-checks: the beads check finds the workspace bd uses (delta)

## MODIFIED Requirements

### Requirement: beads export freshness

The beads check SHALL resolve the beads directory as `bd` does: the
`BEADS_DIR` environment variable when set (a relative value resolved against
the repository root), otherwise `<root>/.beads`. It SHALL fail when
`issues.jsonl` in that directory is missing or contains a line that does not
parse as a JSON object with an `id` field, naming the resolved path. When
the `bd` executable is available AND `bd list --json`, run with the same
`BEADS_DIR`, succeeds, the number of export rows SHALL equal the number of
`bd list` rows. A mismatch SHALL warn, not fail, since the export may
legitimately lag an un-synced local change.

#### Scenario: Corrupt JSONL line fails the check

- **WHEN** the resolved `issues.jsonl` contains a line that is not a JSON
  object
- **THEN** the check reports a `Severity::Error` finding naming the bad line

#### Scenario: BEADS_DIR relocates the export

- **WHEN** `BEADS_DIR=.ddl/beads` is set, `.ddl/beads/issues.jsonl` is valid,
  and no `.beads/` directory exists
- **THEN** the check passes

#### Scenario: A missing export names the resolved path

- **WHEN** neither `BEADS_DIR` nor `<root>/.beads/issues.jsonl` provides an
  export
- **THEN** the check fails with a message naming `<root>/.beads/issues.jsonl`
  and the `BEADS_DIR` override
