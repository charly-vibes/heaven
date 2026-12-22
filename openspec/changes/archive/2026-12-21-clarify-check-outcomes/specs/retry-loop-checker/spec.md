# retry-loop-checker: loops get their own finding kind (delta)

## MODIFIED Requirements

### Requirement: Uncontrolled loops are reported as class-6 hypotheses with a cycle witness

A retry loop SHALL be reported as one kind-`UncontrolledLoop` finding
(serialized `uncontrolled-loop`, class 6), label `hypothesis`, exactly when it
has no declared control: no place on the cycle declares a `capacity`, and no
loop transition consumes a drain place (a declared place no transition
produces into). The witness SHALL name the cycle as `t1 -> p1 -> t2 -> … -> t1`.
No retry-loop finding SHALL use the `UnreachableTerminal` kind.

#### Scenario: Two-transition retry cycle without budget is flagged

- **WHEN** a net contains a cycle (e.g. `attempt` producing `work`/`tried`,
  `retry` consuming `tried` and producing `work`) whose places carry no
  `capacity` and whose transitions consume no drain place
- **THEN** one `uncontrolled-loop`/`hypothesis` finding is emitted with
  exit 6, and the witness traces the cycle edge by edge

#### Scenario: Self-loop without budget is flagged

- **WHEN** a transition consumes and produces the same place, the place has
  no `capacity`, and the transition consumes no drain place
- **THEN** one `uncontrolled-loop` hypothesis is emitted naming the
  transition and the re-consumed place

#### Scenario: A declared-but-unwired budget place does not control the loop

- **WHEN** a drain place is declared but no loop transition consumes it,
  and the loop places carry no `capacity`
- **THEN** the hypothesis stands; the implicit token ceiling is still the
  loop's only control

#### Scenario: A loop finding is not a terminal claim

- **WHEN** a net declares no terminal place and contains an uncontrolled
  loop
- **THEN** the finding's kind is `uncontrolled-loop`, and no
  `unreachable-terminal` finding is emitted
