## ADDED Requirements

### Requirement: The gate decides one event against a net and a log

`heaven gate <net> <log> --phase pre|post` SHALL read one JSON event from stdin
(`transition`, optional `exit` and `actor`) and report a `decision` of `allow`,
`deny`, `needs-judge`, or `halted`. It SHALL NOT write the log. `allow` SHALL
exit 0, `deny` and `halted` 3, and `needs-judge` 5.

#### Scenario: Pre allows an enabled det step

- **WHEN** the proposed `det` transition is enabled after the log is replayed
- **THEN** the decision is `allow`, the exit is 0, and the log is unchanged

#### Scenario: Pre denies a skipped step

- **WHEN** the proposed transition lacks an input token, or would enter a gated
  place without its prior
- **THEN** the decision is `deny`, the exit is 3, and `reason` names the missing
  place

#### Scenario: Pre asks for a judge

- **WHEN** the proposed transition is an enabled `sem` step
- **THEN** the decision is `needs-judge`, the exit is 5, and `judges` lists the
  declared judges

#### Scenario: Post refuses a wrong exit code

- **WHEN** a completed `det` event reports an exit other than `expect_exit`, or
  none
- **THEN** the decision is `deny` and the exit is 3

#### Scenario: Post refuses an undeclared judge

- **WHEN** a completed `sem` event names an actor outside the declared judges
- **THEN** the decision is `deny` and `reason` names the actor

#### Scenario: Post allows a conforming event

- **WHEN** a completed event meets its transition's contract
- **THEN** the decision is `allow` and the exit is 0

### Requirement: The gate halts when it cannot trust its inputs

The gate SHALL answer `halted` when the log contradicts the net or when the net
fails static checks. An unresolved remote outcome in the log SHALL NOT halt it.

#### Scenario: A contradictory log halts the gate

- **WHEN** the log holds an event that replay reports with exit class 3
- **THEN** every decision is `halted`, the exit is 3, and `reason` cites the log
  line

#### Scenario: A net that fails static checks halts the gate

- **WHEN** a `sem` transition produces into an evidence place
- **THEN** the decision is `halted` and `reason` carries the finding

#### Scenario: An unresolved outcome does not halt the gate

- **WHEN** the log holds an event of a transition with `outcome = "unknown"`
- **THEN** later decisions are made on the resulting marking
