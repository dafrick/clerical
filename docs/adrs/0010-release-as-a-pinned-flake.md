# 0010. Release clerical as tagged versions that consumers pin as a flake input

- Status: Accepted
- Date: 2027-01-01
- Authors: @dafrick
- Scope: `**`
- Change: add-repo-foundation
- Supersedes: none
- Overrides: none
- Enforced by: `release-check`, review

## Summary

In the context of projects that run clerical in their own checks, facing a checker whose every new rule can turn their CI
red, we decided to release it as version tags that consumers pin as a Nix flake input, with a version number that says
what an update can break, and not prebuilt binaries, crates.io or following `main`, to achieve updates that a consumer
takes on purpose and builds without a Rust toolchain, accepting that a consumer without Nix builds from source.

## Context

clerical was a module of herdr-voice, built from source there. A second project, agent-works, would have had to pin a
herdr-voice commit and build one subfolder of it (herdr-voice#261). Both known consumers use Nix flakes for their
development environment.

A checker differs from a library: a rule added to it changes no interface, yet makes a consumer's check fail.

## Options considered

1. **Consumers follow `main`**: always current, and broken by any merge here.
2. **Prebuilt binaries on GitHub releases**: work without Nix, but need a build per platform, signing and a download
   step in each consumer, which their environments then have to trust.
3. **crates.io**: familiar to Rust projects, but consumers need a Rust toolchain.
4. **A tagged flake with a package and an overlay**: consumers pin a tag; their lock file fixes the exact source.

## Decision

- A release MUST be a tag `vX.Y.Z` on `main` whose number is the crate's version, with a section in the change log. A tag
  MUST NOT be moved or reused.
- The flake MUST offer clerical as its default package and as an overlay, built from the tagged source with the locked
  crates and no Rust toolchain from the consumer.
- The public interface is the command line, the config, the `--json` output and the rule IDs. Text and TOON output are
  for reading and MAY change at any time.
- **Patch**: a fix; a tool that passed for the right reason still passes.
- **Minor**: a new rule, a stricter rule, a new config key or field. A consumer's check MAY start to fail; the change log
  MUST name each such rule.
- **Major**: anything that breaks a working config or a reader of `--json`, such as a removed rule or key. Before 1.0,
  these come as a minor version.
- Other ways to install MAY be added when a consumer needs them.

## Consequences

- A consumer's CI changes only when it updates its pin, and it finds new rules in the change log first.
- Releases need no build machines or signing here: the consumer's lock file holds the hash of the source.
- Consumers without Nix need `cargo install --git` with the tag, and a Rust toolchain.

## Links

- Semantic Versioning: https://semver.org
- ADR 0003 (who approves a release), ADR 0006, ADR 0009.
- herdr-voice#261: https://github.com/dafrick/herdr-voice/issues/261
