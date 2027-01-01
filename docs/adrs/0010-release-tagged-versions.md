# 0010. Release clerical as tagged versions, for Nix and on crates.io, npm and PyPI

- Status: Accepted
- Date: 2027-01-01
- Authors: @dafrick
- Scope: `**`
- Change: add-repo-foundation
- Supersedes: none
- Overrides: none
- Enforced by: `release-check`, review

## Summary

In the context of projects in any language that run clerical in their own checks, facing a checker whose every new rule
can turn their CI red, we decided to release it as version tags, offered as a Nix flake and on crates.io, npm and PyPI,
with a version number that says what an update can break, and not following `main` nor only one way to install, to
achieve updates that a consumer takes on purpose with the tools it already has, accepting prebuilt binaries per platform
and accounts at three registries.

## Context

clerical was a module of herdr-voice, built from source there. A second project, agent-works, would have had to pin a
herdr-voice commit and build one subfolder of it (herdr-voice#261). Both known consumers use Nix flakes for
their development environment; other projects have a Rust, Node or Python toolchain, or none of these.

A checker differs from a library: a rule added to it changes no interface, yet makes a consumer's check fail.

## Options considered

1. **Consumers follow `main`**: always current, and broken by any merge here.
2. **Only a tagged flake**: consumers' lock files fix the exact source and there is nothing to build here, but it is of
   no use without Nix.
3. **Only crates.io as well**: easy for a Rust tool, but every consumer compiles it and needs a Rust toolchain.
4. **The flake, crates.io, and prebuilt binaries on npm and PyPI**: one command in most projects, but a build per
   platform and three registries to publish to.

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
- Each release MUST be published under the same version as the crate `clerical` on crates.io, and as the package
  `clerical` on npm and PyPI. Those two carry the same static binary for each platform: Linux and macOS, on x86-64 and
  ARM. They MUST NOT run install scripts or download anything when installed.
- The release workflow MUST publish to all of them, after the owner's approval (ADR 0003), with the registries' trusted
  publishing: no registry token is stored in the repo. The exception is a registry's first version where it needs the
  package to exist already, which the owner publishes by hand from the tag.
- A release that stopped halfway MUST be finishable by running it again.

## Consequences

- A consumer's CI changes only when it updates its pin, and it finds new rules in the change log first.
- A version on a registry can be withdrawn but not replaced, so a bad release needs a new number.
- On Windows there is no package; clerical needs Unix terminals and processes.
- The binaries for all platforms are built on one Linux machine; CI runs the ones it has a machine for.

## Links

- Semantic Versioning: https://semver.org
- Trusted publishing: https://crates.io/docs/trusted-publishing, https://docs.npmjs.com/trusted-publishers,
  https://docs.pypi.org/trusted-publishers/
- ADR 0003 (who approves a release), ADR 0006, ADR 0009.
- herdr-voice#261: https://github.com/dafrick/herdr-voice/issues/261
