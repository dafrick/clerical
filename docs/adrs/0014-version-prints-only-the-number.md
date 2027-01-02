# 0014. Make --version print only the version number, and set no time limit for it

- Status: Proposed
- Date: 2027-01-02
- Authors: @dafrick
- Scope: `src/rules/**`, `tests/**`
- Change: none
- Supersedes: none
- Overrides: none
- Enforced by: `test`, `cli-check`, review

## Summary

In the context of agents and scripts that ask a tool for its version all the time, facing extra text around the number
and a request to fail slow tools, we decided that `--version` must print only the version number and that no rule sets a
time limit, and not that a line containing the number is enough nor that a fixed limit fails the check, to achieve an
answer that needs no parsing and a check that gives the same result on every machine, accepting that a slow tool still
passes.

## Context

Agents and scripts run `--version` to see whether a tool is installed and new enough, sometimes at the start of every
session. Text around the number has to be cut off first, and each tool words it differently: `git version 2.54.0`, but
`11.19.1` from npm.

A project that uses clerical asked for only the number, within a configurable time limit, and without side effects such
as writing files or using the network ([#5](https://github.com/dafrick/clerical/issues/5)).

What the guides say:

- **AXI**, principle 10: `-v`, `-V` and `--version` "must all print the bare version and exit 0", fast. To test the
  speed, it says to compare with the fastest the language can manage "rather than an absolute millisecond budget that
  goes flaky across machines".
- **clig.dev** lists `--version` as a usual flag and doesn't say what it prints. It notes that `-v` often means
  "verbose". On speed it is general: print something within 100 ms.

clerical can't follow AXI's way to test the speed: it sees a tool only from outside and doesn't know its language.

## Options considered

For what it prints:

1. **Only the number**: what AXI asks for, and nothing to parse. But many tools, clerical among them, print their name
   too, and dropping it can break a script that expects it.
2. **One line that contains the number**: most tools pass as they are. But every reader still has to find the number.

For speed:

3. **A limit that fails the check**, as asked, with a default that a project can change and several tries: catches a slow
   tool. But one tool takes different times on different machines, so the limit is either flaky or too loose to help, and
   AXI advises against it.
4. **No rule, and a report instead**: measure, show and recommend, without failing anything. But nobody is made to act
   on it.

For side effects:

5. **Check that nothing was written or sent**: clerical can't see this reliably from outside.

## Decision

- A tool MUST have `--version`. It MUST exit 0 and print the version number on one line on stdout, and nothing else, on
  stderr either.
- If the tool accepts `-V`, it MUST print the same. clerical MUST NOT judge `-v`, where the guides differ.
- A rule MUST NOT fail a tool for how long a command takes to answer. Speed belongs in a report that recommends and never
  fails, which is a change of its own ([#15](https://github.com/dafrick/clerical/issues/15)).
- Side effects of `--version` are not checked.

## Consequences

- clerical's own `--version` loses its name, which can break a script that reads it. The change log says so.
- Until the report exists, nothing in clerical notices a slow tool.
- A project that wants a hard limit tests it in its own repo, where it knows the language and the machine.
- The limit after which clerical stops a command that hangs stays: it guards the check and doesn't judge speed.

## Links

- The request: https://github.com/dafrick/clerical/issues/5
- The report: https://github.com/dafrick/clerical/issues/15
- AXI, principle 10: https://axi.md
- clig.dev: https://clig.dev/#arguments-and-flags, https://clig.dev/#robustness-guidelines
- ADR 0008 (the guides), ADR 0009 (what a rule must be).
