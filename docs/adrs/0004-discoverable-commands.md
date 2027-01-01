# 0004. Make every repo command discoverable by people and agents

- Status: Accepted
- Date: 2026-12-14
- Authors: @dafrick
- Scope: `**`
- Change: add-repo-foundation
- Supersedes: none
- Overrides: none
- Enforced by: `just-check`, review

## Summary

In the context of a repo that agents work in as much as people do, facing agents that guess command names, miss checks
and get stuck on prompts, we decided that every repo task is a described `just` recipe named noun-then-verb, and not
scattered scripts nor README instructions, to achieve commands an agent finds and runs right the first time, accepting
one more tool to have installed.

## Context

Carried over from [herdr-voice ADR 0004](https://github.com/dafrick/herdr-voice/tree/main/docs/adrs), where
clerical was a module until January 2027, and cut to what applies here.

Agents learn a repo by listing what is there and trying the obvious. They try `just --list`, `--help` and names
they have seen in other projects; they cannot answer an interactive prompt; they read output, so it must be
parseable and short. ADR 0002 makes checks the main way rules are enforced, which only helps when the checks are
easy to find and run. How clerical's own command line behaves is ADR 0008.

## Options considered

1. **Scripts and README instructions**: no rules, but every agent has to read and guess.
2. **`cargo xtask`**: no extra tool, but a program to write and maintain, and it lists nothing by itself.
3. **Described `just` recipes**: one list with a line per task; `just` comes with the development environment.

## Decision

**Repo commands.** Every task anyone runs in the repo MUST be a recipe in the `justfile`.

- `just` with no recipe and `just help` MUST both print every recipe with its group and one-line description (`just
  --list`). Each recipe MUST have a doc comment; `just-check` fails on one without.
- Names MUST be noun then verb, joined by hyphens, with singular nouns, such as `adr-new` or
  `spec-check`. A small set of standard names MAY stay short because agents try
  them first: `help`, `check`, `test`, `fmt`.
- Every check MUST be a recipe ending in `-check` in the `check` group; `just check` runs them all, in a fixed
  order, and names the one that failed.
- Recipes MUST NOT prompt. Recipes that change things outside the working tree (releases, uploads) MUST need an
  explicit flag and SHOULD offer a dry run.

**Discovery.** `AGENTS.md` MUST tell agents to run `just help` first and `just adr-list <path>` before changing a
file.

## Consequences

- An agent can find every task and every check from one command.
- New recipes need a doc comment and a name that fits; `just-check` enforces both.

## Links

- just, recipe groups and the default recipe: https://just.systems/man/en/
- ADR 0002, ADR 0006, ADR 0008.
