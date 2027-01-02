## ADDED Requirements

### Requirement: The version is printed bare
The rule `version.bare` SHALL fail a tool whose `--version` does not exit 0, or prints anything but one line on stdout
with only a version number. A version number SHALL be one word that starts with a digit, or with `v` and a digit, and
holds only letters, digits and the characters `. - + _ ~ !`. The rule SHALL NOT judge `-v` or how long the answer takes.

#### Scenario: Only the number
- **WHEN** `--version` prints `1.2.0`, `v1.2.0`, `1.2`, `2026.12.16`, `1.2.0rc1` or `1.2.dev3+gabc` and exits 0
- **THEN** `version.bare` passes

#### Scenario: The name before the number
- **WHEN** `--version` prints `mytool 1.2.0`
- **THEN** `version.bare` fails and the message shows what was printed

#### Scenario: More lines
- **WHEN** `--version` prints the number and a second line
- **THEN** `version.bare` fails

#### Scenario: A notice on stderr
- **WHEN** `--version` prints the number on stdout and a notice on stderr
- **THEN** `version.bare` fails and the message shows the notice

#### Scenario: No such flag
- **WHEN** the tool rejects `--version` as an unknown flag
- **THEN** `version.bare` fails and the message gives the exit code

#### Scenario: The number and an error
- **WHEN** `--version` prints only the number and exits 1
- **THEN** `version.bare` fails

### Requirement: -V is judged only where it shows the version
When `-V` exits 0 and prints, on stdout and stderr together, one line that holds the number from `--version`,
`version.bare` SHALL fail unless stdout is the same as for `--version` and stderr is empty. In every other case
`version.bare` SHALL NOT fail for `-V`.

#### Scenario: The name only with -V
- **GIVEN** a tool whose `--version` prints `1.2.0`
- **WHEN** its `-V` prints `mytool 1.2.0`
- **THEN** `version.bare` fails and names the `-V` run

#### Scenario: -V is not accepted
- **WHEN** `-V` exits with an error
- **THEN** `version.bare` passes

#### Scenario: -V means something else
- **WHEN** `-V` exits 0 and prints the help, with the version in its first line
- **THEN** `version.bare` passes
