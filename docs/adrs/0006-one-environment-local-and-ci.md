# 0006. Run everything locally and in CI in one Nix environment, through just

- Status: Accepted
- Date: 2026-12-15
- Authors: @dafrick
- Scope: `**`
- Change: add-repo-foundation
- Supersedes: none
- Overrides: none
- Enforced by: `actions-check`, review

## Summary

In the context of checks that need pinned tools, facing failures that happen only in CI or only on one machine, we
decided that a Nix flake defines the one environment, with every CI job only running a `just` recipe in it, and not a
container image nor CI steps of their own, to achieve every check running the same everywhere, accepting Nix as a
requirement.

## Context

Carried over from [herdr-voice ADR 0019](https://github.com/dafrick/herdr-voice/tree/main/docs/adrs), where clerical was a module until January 2027, and cut to what applies
here.

ADR 0004 makes `just` the entry point for every task. When CI installs tools its own way, a CI failure cannot be
reproduced locally, and agents cannot run what CI runs. A Nix dev shell puts pinned tools on the path of the current
shell and installs nothing system-wide.

## Options considered

1. **Each contributor installs tools; CI installs its own**: nothing to maintain, and the problem stays.
2. **A container image, with CI in the same image**: isolated, but a second definition next to the Nix package.
3. **A Nix flake as the environment, with CI inside it**: one definition, which also builds the package (ADR 0010).

## Decision

- A Nix flake with a lock file MUST define the one environment for building, checking and testing.
- Every check and test MUST be a `just` recipe (ADR 0004) that behaves the same locally and in CI.
- Every CI job MUST only run a `just` recipe in the flake environment; workflows MUST NOT install tools or contain test
  logic of their own.
- A setup without Nix MAY be documented as a fallback; it is not run in CI.

## Consequences

- A failing CI job is reproduced with the same recipe on any machine with Nix.
- The first run is slow while Nix downloads the tools; CI caches them.

## Links

- Nix flakes: https://nix.dev/concepts/flakes
- ADR 0004, ADR 0010.
