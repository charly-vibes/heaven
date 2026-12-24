# Spec Delta

## Purpose

Lets an agent whose only access to heaven is an MCP connection run a skill step
by step, and lets a reader of the result tell claims from confirmations.

## ADDED Requirements

### Requirement: An agent can run a skill with MCP tools alone

The server SHALL offer the tools `list_skills`, `start_run`, `report_step` and
`get_run`. Every instruction the agent needs SHALL be in their results. No tool
SHALL change state on the server.

#### Scenario: The catalog lists runnable skills

- **WHEN** the agent calls `list_skills`
- **THEN** each entry has the skill's id, version and statement

#### Scenario: Starting a run gives the first steps

- **WHEN** the agent calls `start_run` with a listed skill
- **THEN** the result has a run handle, an overview of the skill, and the
  instructions of every step possible from the initial marking

#### Scenario: A skill runs to its end

- **WHEN** the agent reports conforming results for steps offered in `next`
  until a terminal place is marked
- **THEN** the run's `status` is `done`

#### Scenario: An unknown skill is refused

- **WHEN** the agent calls `start_run` with an id that is not in the catalog
- **THEN** the tool reports an error that names the available ids

### Requirement: Only steps the net allows are offered and accepted

`next` SHALL hold exactly the steps the net allows after the accepted ones, each
with its instructions and the result it expects. A report that breaks the net or
the step's contract SHALL be refused with a reason, and SHALL leave the run
unchanged.

#### Scenario: A skipped step is refused

- **WHEN** the agent reports a step that lacks an input token or a gate's prior
- **THEN** `accepted` is false, `reason` names the missing place, and the run
  handle is the one that was sent

#### Scenario: A wrong exit code is refused

- **WHEN** the agent reports a `det` step with another exit code than expected,
  or with none
- **THEN** `accepted` is false and the step is still in `next`

#### Scenario: An undeclared judge is refused

- **WHEN** the agent reports a `sem` step with a judge the step does not declare
- **THEN** `accepted` is false and `reason` lists the declared judges

#### Scenario: A conforming report advances the run

- **WHEN** the agent reports a step in `next` with the result it expects
- **THEN** `accepted` is true, and the new run handle and `next` reflect the step

### Requirement: The run handle carries the run and cannot be edited

A run handle SHALL be enough to continue a run on any server instance. The
server SHALL refuse a handle that it did not issue or that belongs to another
version of the skill.

#### Scenario: A run resumes from its handle

- **WHEN** an agent with no other context calls `get_run` with a handle
- **THEN** it gets the overview, the accepted steps, and the instructions of the
  next ones

#### Scenario: An edited handle is refused

- **WHEN** any character of a handle was changed
- **THEN** the tool reports an error that asks for the last handle exactly as it
  was returned

#### Scenario: A changed skill ends its open runs

- **WHEN** a handle was issued for another version of the skill
- **THEN** the tool reports an error that says to start a new run

#### Scenario: A run has a length limit

- **WHEN** a report would exceed 200 accepted steps
- **THEN** `accepted` is false and `reason` states the limit

### Requirement: Each accepted step says who vouched for it

Each accepted step SHALL be labeled `confirmed` when a person approved it
through a form in the host, and `reported` otherwise. No result SHALL describe a
run or a step as verified by the server.

#### Scenario: An exit code is the agent's word

- **WHEN** a `det` step is accepted
- **THEN** it is labeled `reported`

#### Scenario: A finished run states what it rests on

- **WHEN** `status` is `done`
- **THEN** the result names the steps that rest only on the agent's report

### Requirement: A person answers for the judge human

When a step is reported with the judge `human` and the call declares form
elicitation, the server SHALL ask the person through a form and SHALL NOT accept
the agent's claim. When the call declares none, the server SHALL accept the
claim as `reported`.

#### Scenario: The form shows what is approved

- **WHEN** the server asks a person about a step
- **THEN** the form shows the step's title and the agent's summary, marked as the
  agent's words

#### Scenario: Nothing to approve

- **WHEN** a report would open a form but has no summary
- **THEN** `accepted` is false, `reason` asks for a summary, and no form is sent

#### Scenario: Nobody is asked about a step the net refuses

- **WHEN** a step that the net does not allow is reported with the judge `human`
- **THEN** `accepted` is false and no form is sent

#### Scenario: Approval is confirmed

- **WHEN** the person accepts the form and approves
- **THEN** the step is accepted and labeled `confirmed`

#### Scenario: Refusal stops the step

- **WHEN** the person declines the form, or answers no
- **THEN** `accepted` is false and `reason` says that the person declined

#### Scenario: No answer is not approval

- **WHEN** the form is cancelled
- **THEN** `accepted` is false and `reason` says that nobody answered

#### Scenario: An answer belongs to one question

- **WHEN** an approval arrives with state that was altered, has expired, or was
  issued for another run, step or summary
- **THEN** it is refused

#### Scenario: A host without forms

- **WHEN** the call declares no form elicitation
- **THEN** no form is sent, and the step is accepted and labeled `reported`

### Requirement: Only checked, self-contained skills are hosted

The build SHALL fail when a hosted skill has a lint finding, a check finding, or
an undecided check. It SHALL also fail when a transition has no instructions, or
when a skill needs a file that its document does not contain.

#### Scenario: A skill with a finding does not ship

- **WHEN** `heaven check` reports a finding or `unknown` for a hosted skill
- **THEN** the build fails and names the skill and the finding

#### Scenario: A step without instructions does not ship

- **WHEN** a transition cites no step
- **THEN** the build fails and names the transition

#### Scenario: An external file does not ship

- **WHEN** a resource refers to a file and no code block in the document cites it
- **THEN** the build fails and names the resource

#### Scenario: An embedded script is delivered with its step

- **WHEN** a step refers to a resource whose code block is in the document
- **THEN** the step's instructions include that code block
