# 0012. Accept a quiet stop when the reader closes the pipe, not only exit 0

- Status: Proposed
- Date: 2027-01-02
- Authors: @dafrick
- Scope: `src/rules/**`, `tests/**`
- Change: none
- Supersedes: none
- Overrides: [0008](0008-follow-clig-dev-with-axi-on-top.md)
- Enforced by: `test`, `cli-check`, review

## Summary

In the context of commands whose output goes into a pipe, facing readers that leave before the output ends and two
guides that set no rule for it, we decided that a command must then stop quietly, by exiting 0 or by the signal the
system sends for it, and not that it must exit 0 nor that clerical leaves the case out, to achieve a rule that catches
crashes and error messages but passes commands that follow the Unix custom, accepting that some commands that pass
still fail a script that runs with `pipefail`.

## Context

In `tool list | head -1`, `head` reads one line and leaves. When the tool writes again, the system sends it the signal
SIGPIPE, which ends it unless it chose to ignore the signal; then the write fails with the error EPIPE instead. Nothing
went wrong: the reader has all it wanted.

A project that uses clerical asked for a rule that the tool MUST exit 0 here, naming AXI as the source
([#4](https://github.com/dafrick/clerical/issues/4)). Its real problem is Python, which by default prints an error
(`BrokenPipeError`) and exits 1 or 120. Rust programs can crash in the same place; clerical 0.1.1 does, with exit code
101.

What the guides say:

- **clig.dev** doesn't mention the case. It asks for programs that work well in pipes, names signals as one of the
  mechanisms for that, and says to follow patterns that already exist.
- **AXI's principles** don't mention it either. Its optional JavaScript toolkit exits 0, which shows what its author
  prefers, but it is not something AXI asks of every tool.

What commands do today: `git`, `gh`, `seq` and `cat` are stopped by SIGPIPE, and `rg` exits 0; all are quiet. A Node
program that prints with `console.log` exits 0 quietly too, but one that uses `process.stdout.write` without an error
handler prints an error and exits 1.

A program stopped by a signal has no exit code of its own. A shell shows 128 plus the signal's number, so 141 for
SIGPIPE. In a script with `pipefail` on, 141 makes the whole pipeline count as failed.

Ctrl-C is a different case: there the work was cut short, so exit 0 would mislead. This record doesn't cover it.

## Options considered

1. **Exit 0 only**, as asked: never fails a script with `pipefail`, and is the simplest to state. But neither guide
   asks for it, it fails commands as well behaved as `git`, and it makes authors work against what the system does by
   default.
2. **Any exit code, but no signal**: the command always ends by itself. But it would pass exit 1, which reports a
   failure that did not happen, and fail the Unix custom, for no gain to the caller.
3. **A quiet stop, by exit 0 or by SIGPIPE**: catches every problem behind the request and passes both customs. But it
   is longer to state, and leaves the `pipefail` case to the tool's author.
4. **A setting for which of the two is expected**: serves both sides, but each project would have to settle a question
   that makes no difference to most of them.
5. **No rule**, only fix clerical's own crash: nothing to maintain, but a common and ugly failure stays unseen.

## Decision

- When the reader of its output leaves early, a command MUST stop, and MUST NOT print an error about it.
- A command that would otherwise succeed MUST end in one of these ways: exit 0, be stopped by SIGPIPE, or exit 141
  itself, as a wrapper script does when the command inside it was stopped that way. Any other exit code, a crash or
  another signal fails. A command that has failed keeps its own exit code, so that a failure isn't hidden.
- Exit 0 is what clerical SHOULD recommend where it explains the rule, since it also suits `pipefail`. It MUST NOT
  require it.
- ADR 0008 says that every exit code other than 0, 1 and 2 must be documented by the tool. That does not apply to 141
  here: it is the system's way to report the signal, not a meaning the tool chose. The rest of ADR 0008 holds.

This sets no precedent for a rule that a command must always end with an exit code of its own.

## Consequences

- Python tools need a few lines to pass. Most tools that leave the signal alone pass as they are.
- clerical has to tell a signal from an exit code, and its own command line has to stop quietly.
- A project that wants exit 0 only tests that in its own repo.
- If a guide starts to ask for exit 0, we look at this again in a new record.

## Links

- The request: https://github.com/dafrick/clerical/issues/4
- clig.dev on pipes and signals: https://clig.dev/#simple-parts-that-work-together, https://clig.dev/#signals
- AXI's toolkit, `axi-sdk-js`: https://github.com/kunchenguid/axi
- ADR 0008 (the guides and the exit codes), ADR 0009 (what a rule must be).
