## ADDED Requirements

### Requirement: An unknown flag's error lists the valid flags
For an unknown flag, clerical's error SHALL name it and list every visible flag of the command it was given to, taken from
the definitions clerical parses its arguments with.

#### Scenario: A wrong flag of a subcommand
- **WHEN** a person runs `clerical rules --nope`
- **THEN** clerical exits 2, and the error on stdout names `--nope` and lists `--fields`, `--full` and `--json`

#### Scenario: A wrong flag before the subcommand
- **WHEN** a person runs `clerical --nope rules`
- **THEN** the error lists the flags of `clerical` itself

#### Scenario: A mistake that is not a flag
- **WHEN** a person runs `clerical rules one two`
- **THEN** the error lists no flags
