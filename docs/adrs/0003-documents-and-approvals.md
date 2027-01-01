# 0003. Keep one set of documents, and the owner's approval for what they answer for

- Status: Accepted
- Date: 2026-12-26
- Authors: @dafrick
- Scope: `**`
- Change: add-repo-foundation
- Supersedes: none
- Overrides: none
- Enforced by: `docs-check`, review

## Summary

In the context of a small repo that people and agents change, facing setup steps in the README, one rule written in
three places and every pull request waiting for one person, we decided on four documents with one purpose each and on
the owner as code owner only of what goes out under their name or decides what the checks let through, and not free-form
docs nor the owner approving everything, to achieve guidance that does not drift and fast changes, accepting agent
reviews for most of them.

## Context

Carried over from [herdr-voice ADR 0026](https://github.com/dafrick/herdr-voice/tree/main/docs/adrs), where clerical was a module until January 2027, and cut to what applies
here: this repo holds one crate, so the rules about modules are gone.

Agents look for `AGENTS.md`; Claude Code looks for `CLAUDE.md`. Without a fixed structure, setup steps end up in the
README, user help ends up in agent notes, and one rule is written in three places that drift apart.

Agents do most of the work here. If the owner had to approve every change, every pull request would wait for one
person, and most do not need them: an agent review and the checks catch what the owner would. A few
do, because they carry the owner's name, can publish, or decide what the checks let through.

## Options considered

1. **Free-form documents**: nothing to follow, and drift.
2. **Four documents, one purpose each**: a reader knows where to look; a check can enforce that they exist and link.
3. **The owner owns every file**: the owner sees everything, and everything waits.
4. **The owner owns only what they answer for**: their time goes where only they can decide; GitHub does not enforce
   the agent review that covers the rest.

## Decision

**Documents.** The repo MUST have these files:

- **`README.md`**, for anyone who uses clerical: what it is, a quick start, then configuration and details. It MUST NOT
  hold anything about developing it.
- **`CONTRIBUTING.md`**, for anyone who changes it, person or agent: setup, commands, conventions, tests, how changes
  and releases are made.
- **`AGENTS.md`**, short: it points to the other two, the ADRs and OpenSpec, and holds only what is specific to agents.
  Rules for everyone MUST go in `CONTRIBUTING.md`.
- **`CLAUDE.md`**, one line, `@AGENTS.md`.

**Who approves.**

- The owner MUST be the code owner of exactly these, and of nothing else: the GitHub settings files, workflows and the
  code owner file included; the settings of the dependency and
  secret checks and of the git hooks; and the settings that decide where packages come from and which may run install
  scripts. A path on this list MAY be one that does not exist yet: owning it gates its creation.
- There MUST NOT be a default code owner.
- The `main` branch MUST require a pull request and passing checks, and the code owner's approval where a path has one.
- Every pull request MUST get an independent agent review before it merges: an agent that did not write the change
  reads it against the ADRs that apply, and it merges only when that review has no open findings.
- Releases MUST be approved by the owner in a release environment, so that a tag alone cannot publish.

`docs-check` enforces the documents and that there is no default owner; review keeps the owner's list to what is above.

## Consequences

- Usage is in the README and how to work in CONTRIBUTING, wherever a reader starts.
- Agent guidance cannot drift from contributor guidance, because there is one copy.
- Most pull requests merge on the checks and an agent review. GitHub does not enforce that review: if whoever
  coordinates the work skips it, nothing stops the merge.
- The workflows are owned, but they run recipes and scripts that are not, so an agent-reviewed change can change what a
  workflow does, the release included. The release environment still holds every publish for the owner, but they approve
  a deployment, not the diff behind it.
- GitHub does not count an author's own review, so pull requests are opened by the agent account; otherwise the owner
  could not approve a change to their own paths.

## Links

- AGENTS.md: https://agents.md
- GitHub, about code owners: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners
- ADR 0000, ADR 0001, ADR 0002.
