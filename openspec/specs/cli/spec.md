# cli Specification

## Purpose
Defines how clerical's own command line behaves, so people, agents and scripts can rely on it.

## Requirements

### Requirement: clerical passes its own checks
clerical's command line SHALL follow every rule it checks.

#### Scenario: Self check
- **WHEN** `just cli-check` runs clerical against itself
- **THEN** it exits 0 with no rule turned off

### Requirement: Exit codes
clerical SHALL exit 0 when every rule that is on passed, 1 when one failed or the config or command could not be used,
and 2 for a usage error.

#### Scenario: A failing rule
- **WHEN** the checked tool breaks a rule
- **THEN** clerical exits 1, its output lists the rule, the command and a message, and stderr has one line

### Requirement: Output
clerical SHALL print text in a terminal, TOON otherwise and JSON with `--json`, which is the stable format.

#### Scenario: Read by a script
- **WHEN** a script runs `clerical check` with `--json`
- **THEN** stdout is one JSON object with `failures`, `total`, `rules_run` and `off`
