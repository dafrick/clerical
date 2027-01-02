## Why

An agent that guesses a wrong flag can fix it at once only if the error lists the right ones. ADR 0013 asks for that, and
no rule checks it ([#2](https://github.com/dafrick/clerical/issues/2)). clerical's own errors don't do it either.

## What Changes

- A new rule, `err.unknown-flag`: the error for an unknown flag names that flag and lists the flags of the command.
- clerical reads a command's flags from its `--help`.
- clerical's own error for an unknown flag lists the flags of the command in question, in a new field.

Out of scope: renamed flags (ADR 0013), and a config key for flags that clerical can't find in the help.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `rules`: what the new rule judges, and which flags in a help text count.
- `cli`: clerical's own error lists the valid flags.

## Impact

The next release is a minor version (ADR 0010): a tool that passed can fail the new rule. No new dependency, no new config
key, and no extra runs of the checked tool while the other rules are on.
