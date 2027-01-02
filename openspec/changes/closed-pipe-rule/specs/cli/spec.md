## ADDED Requirements

### Requirement: clerical stops quietly on a closed pipe
When the reader of its stdout or stderr has left, clerical SHALL NOT crash and SHALL print no message about it. It SHALL
exit with the code it would have had otherwise.

#### Scenario: Only the first line is read
- **WHEN** a person runs `clerical rules | head -1`
- **THEN** clerical exits 0 and prints nothing on stderr

#### Scenario: Help and version
- **WHEN** the reader has left before `clerical --help` or `clerical --version` prints
- **THEN** clerical exits 0 and prints nothing on stderr

#### Scenario: A failed check stays failed
- **WHEN** the reader has left before `clerical check` prints its failures
- **THEN** clerical exits 1, and stderr has only its usual line

#### Scenario: Both outputs are closed
- **WHEN** stdout and stderr go into a pipe whose reader has left, and the command line has an unknown flag
- **THEN** clerical exits 2

### Requirement: Lost output is an error
When clerical cannot write its output for another reason than a closed pipe, it SHALL exit 1 and say why in one line on
stderr.

#### Scenario: A full disk
- **WHEN** the output of `clerical rules` goes to a full disk
- **THEN** clerical exits 1 and stderr has one line that names the cause
