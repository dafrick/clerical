# repo-foundation Specification

## Purpose
Defines how the repo is built, checked and approved, so every change meets the same bar locally and in CI.

## Requirements

### Requirement: One environment
The repo SHALL have a Nix shell with every tool its checks need, and every CI job SHALL run a `just` recipe in it.

#### Scenario: Fresh clone
- **GIVEN** a machine with Nix and flakes
- **WHEN** a contributor runs `nix develop -c just check` in a fresh clone
- **THEN** every check runs without installing anything else

#### Scenario: A workflow with its own step
- **WHEN** a workflow step runs `cargo test` directly
- **THEN** `actions-check` fails and names the step

### Requirement: Checks block
`just check` SHALL run every check in a fixed order and stop at the first failure, naming it. The pre-push hook SHALL run
the same checks, but let a Proposed decision record through.

#### Scenario: A check left out
- **WHEN** a `*-check` recipe is not among the steps of `just check`
- **THEN** `just-check` fails and names it

#### Scenario: An undecided record
- **GIVEN** a record with status Proposed
- **WHEN** CI runs
- **THEN** `adr-check` fails until the record is decided

### Requirement: The owner approves what can publish
Changes to workflows and the settings of the checks SHALL need the owner's approval; there SHALL be no
default code owner.

#### Scenario: A default owner
- **WHEN** `.github/CODEOWNERS` gets a `*` line
- **THEN** `docs-check` fails
