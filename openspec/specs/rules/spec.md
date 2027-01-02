# rules Specification

## Purpose
Defines what clerical checks, how a project configures it, and what every rule must offer.

## Requirements

### Requirement: A project configures what clerical may run
clerical SHALL run only the command it is given, with the arguments listed in the config or added by a rule, and the
config's teardown. Unknown config keys SHALL be an error.

#### Scenario: A command that needs an argument
- **GIVEN** a config that lists `get` with `needs_args = true`
- **WHEN** clerical checks the tool
- **THEN** it runs `get` only with `--help` and with an unknown flag

#### Scenario: A misspelled key
- **WHEN** the config has a key clerical does not know
- **THEN** clerical exits 1, names the key and checks nothing

### Requirement: Every rule that is on blocks
A broken rule SHALL make the check fail. A rule SHALL be turned off only in the config and with a reason.

#### Scenario: A rule turned off
- **GIVEN** a config that turns `home.bare-run` off with a reason
- **WHEN** the tool breaks only that rule
- **THEN** clerical exits 0 and its output lists the rule as off

#### Scenario: No reason given
- **WHEN** a config turns a rule off with an empty reason
- **THEN** clerical exits 1 and says a reason is needed

### Requirement: Every rule can be looked up
Every rule SHALL have an ID, a level, a source link and a one-sentence summary, and `clerical rules` SHALL list them.

#### Scenario: Where a rule comes from
- **WHEN** a person runs `clerical rules exit. --fields id,source --full`
- **THEN** the exit-code rules are listed with their sources

### Requirement: Every rule is proven both ways
Every rule SHALL pass on a fixture that follows it and fail on one that breaks it.

#### Scenario: A rule without a fixture that breaks it
- **WHEN** a rule is added to the registry and no fault breaks it
- **THEN** the tests fail and name the rule

### Requirement: No run outlives the check
A run that does not end before the timeout SHALL fail `input.no-prompt`, and a process left after the teardown SHALL fail
`proc.no-leftover` and be stopped.

#### Scenario: A prompt on the terminal
- **WHEN** a command asks a question on `/dev/tty`
- **THEN** the run ends at the timeout and `input.no-prompt` fails

#### Scenario: A background process
- **WHEN** a command leaves a process running that the teardown does not stop
- **THEN** `proc.no-leftover` fails, names the process, and the process is gone afterwards
