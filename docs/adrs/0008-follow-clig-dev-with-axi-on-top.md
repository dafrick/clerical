# 0008. Follow clig.dev with the AXI principles on top

- Status: Accepted
- Date: 2026-12-14
- Authors: @dafrick
- Scope: `src/**`, `tests/**`
- Change: add-repo-foundation
- Supersedes: none
- Overrides: none
- Enforced by: `cli-check`, `test`, review

## Summary

In the context of command-line tools that agents use as much as people do, facing guides that are advice without a
checker and that conflict in places, we decided that clerical's rules come from clig.dev as the base with the AXI
principles on top, with the conflicts settled here, and not from one young agent-CLI standard nor clig.dev alone, to
achieve concrete rules built on the two guides people know, accepting that we settle conflicts ourselves and follow
guides that can change.

## Context

Carried over from [herdr-voice ADR 0004](https://github.com/dafrick/herdr-voice/tree/main/docs/adrs), where clerical was a module until January 2027: its part about the
command line, now stated for any tool instead of one.

There is no settled standard for agent-friendly CLIs. As of December 2026:

- **clig.dev**, the Command Line Interface Guidelines: one long page, stable since 2020 and widely known. Written for
  people, but it already asks for most of what agents need (no prompts without a terminal, data on stdout, `--json`,
  examples in help, errors that say what to do). It is advice, not graded rules.
- **AXI** (axi.md): ten principles for agent-ergonomic CLIs, March 2026. It adds what clig.dev lacks: token-efficient
  output in TOON, small default fields, truncation, counts, explicit empty states and next-step hints. One author, no
  version, no graded rules.
- **anc.dev**, the **CLI Agent Spec** and **OpenCLI**: little adoption or still changing fast.

No checker is mature: the community ones have a handful of stars, stalled within months, or partly only warn.

clig.dev and AXI mostly agree or complement each other. They conflict on two points: where errors go (clig.dev: stderr;
AXI: structured, on stdout) and what a bare command does (clig.dev: short help; AXI: live data).

## Options considered

1. **Adopt one agent-CLI standard and its checker**: ready, but young, little used, and we would follow whatever it
   changes.
2. **clig.dev alone**: stable, but misses token cost, truncation and other agent needs.
3. **clig.dev as the base, AXI on top, conflicts settled here**: concrete rules we control, built on the two guides
   people know.

## Decision

A rule SHOULD come from clig.dev or an AXI principle, and links to it. Where the two conflict, and for what must hold for
agents, a tool that clerical passes behaves like this:

- **No prompts.** It MUST NOT prompt, in a terminal or not.
- **Output.** In a terminal it prints readable text; otherwise TOON; with `--json`, JSON wherever the output goes, the
  stable contract for scripts. Data MUST go to stdout.
- **Errors.** A failure MUST exit non-zero, print a structured error (what failed, what to do) on stdout in the selected
  format, and print a one-line message on stderr.
- **Exit codes.** 0 for success, 1 for an error, 2 for a usage error, including any unknown flag or argument.
  Every other code MUST be documented in `--help` and the README.
- **Bare command.** With no arguments it MUST show a home view: status and a few next commands.
- **Lists.** A list MUST show a few fields per item by default, cut long text with its size and a way to see all of it,
  include totals, and say explicitly when it is empty.
- **Next steps.** Text and TOON output SHOULD end with suggested next commands; `--json` output MUST NOT carry them.
- **Help.** Every subcommand MUST have a short `--help` with at least one example.
- **Changes.** Commands that change state MUST be safe to repeat; those that download or write files MUST offer
  `--dry-run`.
- **Color.** Color and animation MUST appear only in a terminal and MUST respect `NO_COLOR`.
- **Processes.** A command MUST NOT leave processes behind that its documented way of stopping does not stop.

clerical checks what of this a program can see from outside. What it does not check yet is a rule to add (ADR 0009), and
what needs judgment, such as how clear help and errors are, stays with the checked tool's own review.

## Consequences

- A project that adopts clerical adopts these answers, and turns a rule off with a reason where it disagrees.
- A change in either guide matters only when we decide it does.
- People get the same benefits as agents: examples in help, clear errors, no surprise prompts.

## Links

- Command Line Interface Guidelines: https://clig.dev
- AXI: https://axi.md, https://github.com/kunchenguid/axi
- TOON: https://toonformat.dev
- Not adopted: https://anc.dev, https://github.com/cli-agent-spec/cli-agent-spec, https://github.com/CodyEngel/axi-axi
- ADR 0009.
