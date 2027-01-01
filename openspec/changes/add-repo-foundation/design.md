## Context

The source is `modules/clerical` of herdr-voice at b202780: a standalone crate with its own lock file, licence and
cargo-vet records. Its checks, recipes, hooks and CI were herdr-voice's.

## Goals / Non-Goals

Goals: another repo can use clerical with one flake input; adding a rule touches few places and cannot be half done; the
same discipline as herdr-voice, without what only a multi-module repo needs.

Non-goals: changing any rule; supporting plugins; macOS as a tested platform.

## Decisions

1. **History by `git filter-repo`.** Each commit that touched the module, with its author and date. The rewritten commits
   lose their signatures, and `#N` in their messages means a herdr-voice pull request.
2. **Governance is copied and trimmed, not shared.** A shared repo of checks would be a third thing to version. The
   copied records name the herdr-voice record they come from and are Accepted, since the owner decided them there. The
   owner accepted the two new ones (ADR 0009, ADR 0010).
3. **Left out** from herdr-voice: its records on security and on trusting dependencies, since clerical is not security
   critical (the owner's decision; they were to be 0005 and 0007, so those numbers stay unused), and with them cargo-vet,
   CodeQL, Scorecard and the required security review. cargo-deny, gitleaks and zizmor stay: they cost seconds. Also
   user journeys, checks that pick what a change affects and time budgets (the full check
   is short), the dev container, and issues opened when `main` is red.
4. **The package builds with the consumer's nixpkgs**, not the pinned toolchain, so a consumer fetches no Rust overlay.
   The flake check therefore tests clerical with nixpkgs' Rust as well.
5. **Rules by area.** `src/rules/<area>.rs` holds the rules whose ID starts with that area. A check returns findings
   without a rule ID, and the runner adds it, so a check cannot report under another rule's name.
6. **Faults in one table** in `tests/rules.rs`; a test compares it with `clerical rules`.
7. **Repository settings** (the owner, or an agent with a short grant):
   - ruleset on `main`: pull request with code-owner review, linear history, no force push or deletion, and the required
     check `required`;
   - ruleset on tags `v*`: no update or deletion;
   - environment `release`: the owner as required reviewer, tags `v*` only;
   - on: private vulnerability reporting, Dependabot security updates, secret scanning with push protection, immutable
     releases.

## Risks / Trade-offs

- The copied checks drift from herdr-voice's. Accepted: they are small and tested.
- The macOS package is built by nobody here; the README says what does not work there.
