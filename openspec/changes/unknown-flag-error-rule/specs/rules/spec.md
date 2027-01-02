## ADDED Requirements

### Requirement: An unknown-flag error names the flag and lists the valid ones
For the bare command and every listed subcommand, with and without `--json`, the rule `err.unknown-flag` SHALL fail when
the structured error on stdout does not name the unknown flag, or leaves out a flag that the command's own `--help`
defines. A flag with several names SHALL count as listed when one of them is there. The error may leave out `--help` and
`--version` and, for a subcommand, the flags that the tool's main help defines.

#### Scenario: The error only points to the help
- **GIVEN** a subcommand whose help defines `--full` and whose main help does not
- **WHEN** its error names the unknown flag and says only "run --help"
- **THEN** `err.unknown-flag` fails, and its message names `--full`

#### Scenario: The list is there, but not the unknown flag
- **WHEN** the error lists every flag but does not say which one was unknown
- **THEN** `err.unknown-flag` fails

#### Scenario: A flag that works everywhere
- **GIVEN** a `--json` that both the main help and the subcommand's help define
- **WHEN** the subcommand's error leaves it out
- **THEN** the rule passes for that subcommand

#### Scenario: The bare command
- **GIVEN** a tool whose main help defines `--json`
- **WHEN** the bare command's error leaves `--json` out
- **THEN** `err.unknown-flag` fails for the bare command

#### Scenario: A longer flag with the same start
- **WHEN** the help defines `--json` and the error lists only `--jsonl`
- **THEN** `err.unknown-flag` fails, and its message names `--json`

#### Scenario: Only one format is wrong
- **WHEN** the TOON error lists the flags and the `--json` error does not
- **THEN** `err.unknown-flag` fails

#### Scenario: Another rule's failure
- **WHEN** the run ends at the timeout, exits 0 or prints no structured error
- **THEN** `err.unknown-flag` reports nothing for it, as the rules for those do

### Requirement: Only a flag's own entry in the help counts
clerical SHALL take a command's flags only from the lines of its help that define them, and SHALL skip a line when that is
in doubt. When it finds none, or cannot read the command's help or the main help, `err.unknown-flag` SHALL judge only
whether the error names the unknown flag.

#### Scenario: A flag that is only mentioned
- **GIVEN** a help that names `--old` in a description, also at the start of a wrapped line, and in an example
- **WHEN** the error does not list `--old`
- **THEN** the rule passes

#### Scenario: A flag of another command
- **GIVEN** a main help that shows `--force` below the command `add`
- **WHEN** the bare command's error does not list `--force`
- **THEN** the rule passes

#### Scenario: A help without flags
- **GIVEN** a help that only says how to call the command
- **WHEN** the error names the unknown flag and lists nothing
- **THEN** the rule passes
