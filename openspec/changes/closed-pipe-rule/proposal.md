## Why

In `tool list | head -1`, `head` leaves before the output ends. Some tools then crash or print an error, though nothing
went wrong. A project asked for a rule ([#4](https://github.com/dafrick/clerical/issues/4)), and ADR 0012
decides what the rule asks for. clerical 0.1.1 has the problem itself: it crashes with exit code 101.

## What Changes

- A new rule, `out.closed-pipe`: when the reader of its output has left, a command stops, prints no error, and exits 0,
  is stopped by SIGPIPE or exits 141. **It can turn a check red that passed before**, so the change log names it.
- clerical itself stops quietly when the reader of its output has left.

Out of scope: output to a full disk or a terminal that closes, as things to check; Ctrl-C; a setting for which ending is
expected.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `rules`: the new rule, and which rule a run that hangs on a closed pipe fails.
- `cli`: what clerical does when the reader of its output has left.

## Impact

The rules, how a run is set up and judged, and every place clerical prints. The config and the `--json` fields stay the
same. No new dependency. Each command and each `--help` runs once more.
