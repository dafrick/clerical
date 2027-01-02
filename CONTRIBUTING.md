# Contributing

This guide is for anyone who changes this repo, person or agent. Like every doc here, it holds only what the code,
`just help`, `--help` and the [ADRs](docs/adrs/) don't say ([Writing docs](#writing-docs)). How to use clerical is in
[README.md](README.md).

**First build.** Clone the repo, run `nix develop` ([below](#development-environment)), then `just hook-install`,
`just help` to see every task, and `just check`. It runs every check CI runs and stops at the first failure, naming it.

## Adding a rule

What a rule must be is [ADR 0009](docs/adrs/0009-general-blocking-rules-with-stable-ids.md); where it comes from,
[ADR 0008](docs/adrs/0008-follow-clig-dev-with-axi-on-top.md). Each step fails until the next one is done:

1. **Plan.** A new rule changes what consumers' checks accept, so it starts as an OpenSpec change
   ([below](#how-a-change-is-made)) that adds it to the `rules` spec.
2. **Fixture.** Teach `tests/fixtures/fixture-cli`, a small CLI that follows every rule, to break only the new one when
   `FIXTURE_FAULT=<fault>` is set.
3. **Test.** Add a row to `faults!` in `tests/rules.rs`: the fault and the rules it breaks. Run `just test`; it fails.
4. **Rule.** In the file of its area in `src/rules/`, add a `const` `Rule` (ID `area.what`, level, source link, a
   one-sentence summary) with its check below it, and list it in `RULES` in `src/rules/mod.rs`. A new area is a new file.
   The check runs the command through `cx.run`, which never repeats a run another rule made, and returns
   `cx.finding(…)` for each way it failed.
5. **Itself.** clerical must pass the rule too: `just cli-check`.
6. **Change log.** Name the rule under `## Unreleased` in [CHANGELOG.md](CHANGELOG.md): consumers look there when an
   update turns their check red. Move it to the README's table of what clerical checks too.

A rule that needs to know something about the checked tool gets a key in the config (`src/config.rs`), described in the
README. Choose the ID with care: it can't be changed later.

## How a change is made

1. **Propose.** Every change to behaviour, an interface or the repo's rules starts as an OpenSpec change in
   `openspec/changes/<name>/`: `proposal.md`, `design.md`, spec changes and `tasks.md` (ADR 0001). Fixes that change no
   behaviour need none.
2. **Decide.** A decision that reaches beyond the change gets an ADR (ADR 0000); decisions inside the change go in its
   `design.md`.
3. **Review.** The change is reviewed before work starts. Every review, of a change or a pull request, checks it
   against the Accepted ADRs that apply to the changed files (`just adr-list <path>`), and every finding cites the rule
   it relies on (ADR 0002).
4. **Apply.** The pull requests that implement the change tick its tasks as they do them. `just check` must pass, the
   change gets an independent agent review (by an agent that did not write it) with no open findings, and the owner approves it if it touches a path [`.github/CODEOWNERS`](.github/CODEOWNERS) gives them
   (ADR 0003).
5. **Archive.** A pull request of its own ticks the last task and runs `openspec archive <change> --yes`, which folds
   the spec changes into `openspec/specs/`. `spec-check` fails a change whose tasks are all ticked but that is not
   archived. A new spec needs a `## Purpose` in its change, or the archived spec fails the check.

OpenSpec is the only planning tool; do not add others.

## Releases

What a version number promises is [ADR 0010](docs/adrs/0010-release-tagged-versions.md).

1. In a pull request, set the version in `Cargo.toml`, run `cargo check` so `Cargo.lock` follows, and rename
   `## Unreleased` in [CHANGELOG.md](CHANGELOG.md) to `## <version>`. That section is the text of the release. Update the
   version in the README's examples.
2. After the merge, `just release-publish` on `main` shows where it would be published.
3. Tag the merge commit and push the tag: `git tag -m "clerical X.Y.Z" vX.Y.Z && git push origin vX.Y.Z`. `release.yml`
   runs every check at the tag, waits for the owner's approval in the `release` environment, and publishes to crates.io,
   PyPI, npm and GitHub. If it stops halfway, run it again: it skips what is there.

Tag only a commit whose CI on `main` is green: a tag can't be moved or used again, so if the checks fail at the tag, that
version is lost and the fix gets the next number.

## Repository settings

Set by the owner, or by an agent with a short grant:

- ruleset on `main`: pull request with code-owner review, linear history, no force push or deletion, and the required
  check `required`;
- ruleset on tags `v*`: no update or deletion;
- environment `release`: the owner as required reviewer, tags `v*` only;
- on crates.io, npm and PyPI: a trusted publisher for each package (ADR 0010, ADR 0011) with this repository, the workflow
  `release.yml` and the environment `release`; on npm with direct publishing allowed. crates.io and npm need a first
  version before they let you set one, so that one is published by hand; on npm before the tag, as only publishing shows whether npm takes a name. npm drops a publisher that is
  not used within two days: set it right before approving the first release that the workflow publishes there.
- on: private vulnerability reporting, Dependabot security updates, secret scanning with push protection, immutable
  releases.

## Development environment

Everything runs in one Nix environment, the same one CI uses (ADR 0006); `nix/shell.nix` says what it holds. Install Nix
with flakes, then `nix develop`, or `direnv allow` once. Without Nix (not checked in CI), install what `nix/shell.nix`
lists; rustup reads the Rust version from `rust-toolchain.toml`.

The tests need Linux: `proc.no-leftover` reads `/proc`.

## Commands and checks

Every task is a `just` recipe (ADR 0004); `just help` lists them.

- The pre-push hook runs every check but lets a Proposed ADR through. Never skip it (`--no-verify`, `LEFTHOOK=0`), and
  never push to find out whether CI passes. When CI fails on something that passed locally, treat it as a bug, not
  something to rerun until green.
- `just flake-build` and `just dist-verify` are not in `just check`, since they build everything again: run them when you
  change `nix/`, `flake.nix`, the dependencies, the fixture or `scripts/dist.ts`. CI always runs them.
- A new check is a script in `scripts/check/` with a test that holds a failing example, and a `*-check` recipe in
  `check_steps` (`justfile`). It prints each problem as `file:line: rule: message`.
- A workflow job runs one `nix develop -c just <recipe>` and nothing else (ADR 0006), and goes into the `needs:` list of
  the `required` job, the only CI job the `main` ruleset names.

## Writing docs

- Docs hold only what the code, `just help`, `--help` and the ADRs don't already tell you. Point to those instead of
  restating them.
- A README leads with what the thing is, then how to install and use it, then the details.
- Keep docs short, so a code change rarely needs a docs change.

## Conventions

- **Writing:** plain words, short sentences, no jargon and no filler, in docs, specs, ADRs, output and error messages.
- **Rules are checks:** a mechanical rule gets a blocking check in the same change, using the strongest tool that works
  (types, then linters, then scripts); judgment calls go to review. Exceptions are inline, with a reason (ADR 0002).
- **Security:** no secrets in the repo or test data; add dependencies sparingly. Report vulnerabilities
  privately, as [SECURITY.md](SECURITY.md) explains.
- **General:** clerical, its docs and its tests name no tool it checks, except as history (ADR 0009).
