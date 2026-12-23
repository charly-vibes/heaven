# Getting started

## Install

```sh
cargo install --locked heaven-cli
heaven --version
```

The crate is `heaven-cli`; the binary is `heaven`. Prebuilt binaries are not
published yet; see [Status](status.md).

## Check a net

```sh
curl -fsSLO https://raw.githubusercontent.com/charly-vibes/heaven/main/examples/verification.toml
heaven check --json verification.toml
```

The command exits 0. The part that matters is under `data`:

```json
{"budget":100000,"findings":[],"outcome":"exhausted","states":4,"token_ceiling":8}
```

`exhausted` means all 4 reachable states were explored, so the empty `findings`
list is a result about the whole declared process.

## Replay a log

A log has one JSON object per line. This one claims completion without running
the tests:

```sh
echo '{"transition": "claim_done", "exit": 0, "actor": "human"}' > log.jsonl
heaven replay --json verification.toml log.jsonl
```

The command exits 3, with this witness:

```text
log line 1: `claim_done` is not enabled (no token in tests_green)
```

Add `--require-terminal` to also reject a log that stops before the process is
finished.

## Use it in CI

```sh
heaven check --fail-on-unknown skill.toml
```

Any nonzero exit fails the job. Without `--fail-on-unknown`, a run that hits its
budget exits 0 because it found no violation, even though it proved nothing.

Next: [see why this works](theory/tokens.md), or go straight to
[migrating one of your own skills](examples/migrate.md).
