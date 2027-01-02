# releases Specification

## Purpose
Defines how other projects get clerical and what a version number promises them.

## Requirements

### Requirement: Another flake can use clerical
The flake SHALL offer clerical as `packages.<system>.default` and through `overlays.default`, and need no Rust toolchain
from the consumer.

#### Scenario: A pinned input
- **GIVEN** a flake with clerical at a tag as an input
- **WHEN** it puts the default package in its shell
- **THEN** `clerical` is on the path at that version

### Requirement: A release is one version everywhere
A release SHALL be a tag `vX.Y.Z` that matches the version in `Cargo.toml` and a section of `CHANGELOG.md`.

#### Scenario: A tag that does not match
- **WHEN** `v0.2.0` is pushed while `Cargo.toml` says 0.1.0
- **THEN** the release fails and nothing is published

### Requirement: New and stricter rules are announced
A version that adds or tightens a rule SHALL be at least a minor version, and its change log section SHALL name the rule.

#### Scenario: A consumer's check turns red
- **WHEN** a consumer moves to a version with a new rule that its tool breaks
- **THEN** the rule is named in that version's section
