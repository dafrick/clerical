# 0015. Leave tips in --json output to review, without a rule

- Status: Proposed
- Date: 2027-01-02
- Authors: @dafrick
- Scope: `src/rules/**`, `tests/**`
- Change: none
- Supersedes: none
- Overrides: none
- Enforced by: review

## Summary

In the context of tools that end their output with a tip on what to run next, facing a request to fail tools whose
`--json` output carries such tips, we decided that clerical has no rule for it, and not that it looks for certain field
names nor for tips that name the tool's own command, to achieve a checker that fails only what the guides ask for or
what does harm, accepting that tips in `--json` go unnoticed by clerical.

## Context

A tip such as "next, run this" helps a person or an agent reading the output. `--json` is for scripts, which can't use
it. ADR 0008 therefore says that `--json` output MUST NOT carry next steps.

A project that uses clerical asked for a rule that fails any `--json` output with a field called `help`, `hints`, `next`
or `suggestions`, or other names set in the config ([#3](https://github.com/dafrick/clerical/issues/3)). It gives no
case where such a field did harm.

What the guides say:

- **clig.dev** wants tools to suggest next commands, and calls `--json` the stable output for scripts. It doesn't say
  whether the two may mix.
- **AXI**, principle 9, wants tips in the normal output. It has no guidance on a `--json` flag. The request names it as a
  source, but it doesn't say this.

So only our own ADR 0008 asks for it. A field name also doesn't settle what a field is: `next` is a common name for the
next page of a list, which is data.

## Options considered

1. **By field name**, as asked: catches every tip with a usual name. But it fails good tools that use those names for
   data, and each of them needs a setting to get around it.
2. **Narrowly**: fail only when such a field also mentions the tool's own command. It rarely fails a good tool. But it
   misses vague tips, and is still a guess at what a text means.
3. **No rule**: nothing to maintain and no false alarms. But nothing in clerical checks this part of ADR 0008.

## Decision

- clerical MUST NOT have a rule about tips in `--json` output.
- ADR 0008 still holds: `--json` output MUST NOT carry next steps. Whether a field is a tip or data is a judgment call,
  which ADR 0008 leaves to the checked tool's own review.
- A project MAY test it in its own repo, where it knows its fields.

We look at this again if a guide asks for it, or if tips in `--json` turn out to do harm.

## Consequences

- A tool can pass clerical and still carry tips in `--json`.
- There is no setting to learn and no exception to write for a field called `next`.

## Links

- The request: https://github.com/dafrick/clerical/issues/3
- clig.dev: https://clig.dev/#output, https://clig.dev/#future-proofing
- AXI, principle 9: https://axi.md
- ADR 0002 (checks and judgment calls), ADR 0008 (the guides), ADR 0009 (what a rule must be).
