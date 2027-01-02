# 0013. Make an unknown-flag error name the flag and list every valid one

- Status: Proposed
- Date: 2027-01-02
- Authors: @dafrick
- Scope: `src/rules/**`, `tests/**`
- Change: none
- Supersedes: none
- Overrides: none
- Enforced by: `test`, `cli-check`, review

## Summary

In the context of agents that guess flags and often guess wrong, facing errors that refuse a flag without saying which
ones exist, we decided that the error must name the unknown flag and list all the flags the command takes, and not that
one valid flag nor the unknown flag's name alone is enough, to achieve a mistake that is corrected in one step,
accepting long errors for commands with many flags.

## Context

What an agent does after a wrong flag depends on the error. If it says only "no such flag", the agent has to run
`--help`, read it and try again. If it lists the flags that exist, the next try can be right.

clerical already checks that an unknown flag is refused with the right exit code, and that the error is structured. It
doesn't look at whether the error helps.

A project that uses clerical asked that the error name the unknown flag and at least one valid one, and for a setting
that lists renamed flags, whose old name must lead to the new one ([#2](https://github.com/dafrick/clerical/issues/2)).

What the guides say:

- **AXI**, principle 6, asks for all of it: the unknown flag is "rejected by name and the command's valid flags are
  listed", so that the error is "self-correcting in one turn". It also asks that a renamed flag point to its new name.
- **clig.dev** is weaker: make errors teach, and suggest what was meant when you can guess it. It never asks for a list,
  and warns that too much text hides the problem.

clerical 0.1.1 names the unknown flag and points to `--help`, so it doesn't follow AXI here itself.

## Options considered

1. **The name and every valid flag**: what AXI asks for, and the only option that reliably saves the extra call. But the
   error is long for a command with dozens of flags.
2. **The name and at least one valid flag**, as asked: short, and "did you mean …?" passes. But an error can pass by
   luck, and a close match is no help when the guess was far off.
3. **Only the name**: most commands do it already, so the check would rarely find anything, and the extra call stays.

For renamed flags:

4. **A list of them in the config**: what AXI and the request ask for. But clerical can't find a renamed flag from
   outside, so each project would keep the list by hand, and no project has one to check yet.

## Decision

- The error for an unknown flag MUST name that flag and MUST list every flag of the command it was given to.
- What counts as the command's flags is what its own `--help` shows. The error MAY leave out flags that work everywhere:
  `--help`, `--version` and those the tool's main help lists.
- If clerical finds no flags in the help, it MUST judge only whether the error names the unknown flag.
- The rule is separate from the one on the exit code, so a project MAY turn one off and keep the other (ADR 0009).
- Renamed flags are not checked for now. We look at them again when a project has one.

clig.dev's warning about noise does not outweigh this: the list is what the reader needs at that moment.

## Consequences

- Many argument parsers don't list the flags by default, so most tools, clerical among them, need a change to pass.
- The rule relies on help that clerical can read. A flag the help leaves out is not missed in the error either.
- A project with very many flags on one command can turn the rule off, with a reason.

## Links

- The request: https://github.com/dafrick/clerical/issues/2
- AXI, principle 6: https://axi.md
- clig.dev: https://clig.dev/#help, https://clig.dev/#errors
- ADR 0008 (the guides), ADR 0009 (what a rule must be).
