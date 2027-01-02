## Why

Agents and scripts ask a tool for its version all the time, and text around the number has to be cut off first. ADR 0014
decides that `--version` prints only the number. clerical does not check it yet, and its own `--version` prints its name
too. The request is [#5](https://github.com/dafrick/clerical/issues/5).

## What Changes

- A new rule, `version.bare`: `--version` exits 0 and prints only the version number. Where `-V` shows the version too,
  it prints the same.
- clerical's own `--version` and `-V` print `0.1.1` instead of `clerical 0.1.1`. A script that reads the old text breaks.
- The change log names both, since a tool that passed before can now fail. This needs a minor version (ADR 0010).

Out of scope, by ADR 0014: a time limit, side effects, and `-v`. Also left out: color, a run in a terminal, `--version`
with `--json`, and `--version` on subcommands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `rules`: what a tool's `--version` and `-V` must print.

The `cli` spec stays as it is: it already says that clerical follows every rule it checks.

## Impact

- Code: `src/rules/version.rs` (new), `src/rules/mod.rs`, `src/main.rs`, the fixture and the tests.
- `scripts/dist.ts` compares clerical's `--version` with the old text, so it changes with it. Nothing else in the repo
  reads that output.
- No new config key and no new dependency.
