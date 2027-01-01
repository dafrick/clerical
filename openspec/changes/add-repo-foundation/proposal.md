## Why

clerical was a module of herdr-voice. agent-works wants to check its own command line with it, and would have had to pin
a herdr-voice commit and build a subfolder of it. Rules for a second project also belong somewhere neither project owns.
See herdr-voice#261.

## What Changes

- clerical gets its own repo, with the history of its files.
- It is a flake: a package and an overlay that another project pins by tag.
- The repo gets the working rules of herdr-voice, cut to one crate: decision records, planned changes, one Nix
  environment, `just` recipes, blocking checks, owner approval for what can publish.
- Each rule sits next to its check, in one file per area, and a test fails when a rule has nothing that breaks it.
  The rules themselves do not change.

Out of scope: new rules, the registries (crates.io, npm, PyPI: the change publish-to-registries), and the change in herdr-voice that replaces its module with this
flake.

## Capabilities

### New Capabilities

- `rules`: what clerical checks and how a project configures it (the behaviour it already has).
- `cli`: how clerical's own command line behaves (the behaviour it already has).
- `repo-foundation`: how the repo is built and checked.
- `releases`: how other projects get clerical and what a version promises.

### Modified Capabilities

None.

## Impact

Consumers: herdr-voice (moves from its module to the flake) and agent-works (new).
