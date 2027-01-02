## ADDED Requirements

### Requirement: A closed pipe is a quiet stop
`out.closed-pipe` SHALL run the bare command, each listed command without `needs_args`, and the `--help` of every one,
with a stdout whose reader has already left, and with the system's default for SIGPIPE. It SHALL judge only those that
exit 0 in a normal run. Such a command SHALL exit 0, be stopped by SIGPIPE or exit 141, and SHALL print nothing on
stderr that its normal run does not print there too. Text that differs only in numbers, times, IDs or progress SHALL
count as the same.

#### Scenario: Stopped by the system
- **WHEN** a command is stopped by SIGPIPE at its first write and prints nothing on stderr
- **THEN** the rule passes

#### Scenario: A quiet end of its own
- **WHEN** a command notices the closed pipe and exits 0, or 141, without a message
- **THEN** the rule passes

#### Scenario: An error message
- **WHEN** a command exits 0 but prints `Broken pipe` on stderr, which its normal run does not
- **THEN** the rule fails and shows that line

#### Scenario: Another exit code
- **WHEN** a command prints nothing on stderr but exits 1, or is stopped by a signal other than SIGPIPE
- **THEN** the rule fails and says how the command ended

#### Scenario: A command that does not stop
- **WHEN** a command is still running at the timeout after its reader left
- **THEN** the rule fails

#### Scenario: Only the help fails
- **WHEN** a command stops quietly but its `--help` prints an error
- **THEN** the rule fails and names the `--help` run

#### Scenario: Messages that change from run to run
- **GIVEN** a command that prints `took 900 ms` on stderr in one run and `took 1 s` in the next
- **WHEN** it stops quietly
- **THEN** the rule passes

#### Scenario: A command that fails anyway
- **WHEN** a command exits 1 in its normal run
- **THEN** the rule does not judge it

#### Scenario: clerical started with SIGPIPE ignored
- **GIVEN** a program that ignores SIGPIPE and starts clerical
- **WHEN** clerical checks a command that leaves the signal alone
- **THEN** SIGPIPE stops the command and the rule passes

## MODIFIED Requirements

### Requirement: No run outlives the check
A run that does not end before the timeout SHALL be stopped and SHALL fail `input.no-prompt`, or `out.closed-pipe` if it
is that rule's run with a closed pipe. A process left after the teardown SHALL fail `proc.no-leftover` and be stopped.

#### Scenario: A prompt on the terminal
- **WHEN** a command asks a question on `/dev/tty`
- **THEN** the run ends at the timeout and `input.no-prompt` fails

#### Scenario: A hang on a closed pipe
- **WHEN** a command ends in every normal run but hangs when its reader has left
- **THEN** the run ends at the timeout and only `out.closed-pipe` fails

#### Scenario: A background process
- **WHEN** a command leaves a process running that the teardown does not stop
- **THEN** `proc.no-leftover` fails, names the process, and the process is gone afterwards
