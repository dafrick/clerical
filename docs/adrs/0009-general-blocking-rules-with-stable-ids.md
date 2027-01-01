# 0009. Keep every rule general, blocking and in one registry, with an ID that never changes

- Status: Accepted
- Date: 2027-01-01
- Authors: @dafrick
- Scope: `src/**`, `tests/**`
- Change: add-repo-foundation
- Supersedes: none
- Overrides: none
- Enforced by: `test`, `cli-check`, review

## Summary

In the context of several projects checking their CLIs with clerical and asking it for more rules, facing rules that fit
one tool, warnings people ignore and configs that break on an update, we decided that every rule is general, either
blocks or is off with a reason, lives in one built-in registry and keeps its ID forever, and not plugins, severities or
per-project rules, to achieve a checker that is easy to extend and safe to update, accepting that what is special to one
tool is tested in that tool.

## Context

herdr-voice ADR 0004 already asked that the checker be general, never only warn, need a reason for a rule turned off, and
pass its own checks; those rules are restated here. What is new is what more than one consumer needs: herdr-voice checks
`earful` with it, and agent-works will check `aw` and wants rules clerical lacks. Their configs name rule IDs, and their
CI fails when a rule does.

## Options considered

1. **Plugins or rules written in the config**: each project adds what it likes, but there is an interface to keep
   stable and rules that no one else benefits from or reviews.
2. **Severities (error, warning, info)**: easy adoption, but a warning that does not block is soon ignored (ADR 0002).
3. **One built-in registry of general, blocking rules**: a new rule is a pull request here; everyone gets it, tested
   the same way.

## Decision

- **General.** A rule MUST make sense for any command-line tool, and clerical MUST NOT depend on, or name, a tool it
  checks. What differs between tools (which subcommands, where a list is in the output) goes in the config. What only one
  tool needs is tested in that tool's repo.
- **Black box.** A rule MUST judge only what a run shows from outside: output, exit code, time, processes left behind.
- **Blocking.** A rule that is on fails the check; there are no warnings. A project MAY turn a rule off only with a
  reason in its config.
- **One registry.** Every rule is an entry in one list in the code, with an ID, a level, a link to its source, a
  one-sentence summary and its check. There are no plugins.
- **Proven both ways.** Every rule MUST have a fixture that passes it and one that breaks it, and a test that fails when
  a rule has none.
- **Stable IDs.** A rule's ID is public. It MUST NOT be renamed, and the ID of a removed rule MUST NOT be used again for
  something else. A check that would judge something new gets a new ID.
- **Itself.** clerical's own CLI MUST pass its own checks.

## Consequences

- Adding a rule touches the fixture, its test, one file of rules and the registry; nothing else.
- A project that wants a rule asks or sends a pull request here, and waits for a release.
- A wrong ID stays; we think about names before the first release that has them.

## Links

- ADR 0002, ADR 0008, ADR 0010.
- herdr-voice#261: https://github.com/dafrick/herdr-voice/issues/261
