# The single entry point for every repo task (ADR 0004). Run `just` or `just help` to list the recipes.

# List every recipe with its group and description (the default)
[group('help')]
help:
    @{{just_executable()}} --justfile {{justfile()}} --list --unsorted

# Build clerical (debug) into target/debug/clerical
[group('dev')]
debug-build:
    cargo build --locked

# Run every test, clerical's and the repo scripts'; one that leaves a process running or a file in its TMPDIR fails
[group('dev')]
test:
    node scripts/guard.ts cargo test --locked
    node scripts/guard.ts node --test 'scripts/**/*.test.ts'

# Format the Rust code in place (rustfmt)
[group('dev')]
fmt:
    cargo fmt

# Install the git hooks (lefthook.yml) in this clone: every check before each push, the fast ones before each commit
[group('dev')]
hook-install:
    lefthook install

# Build the package consumers get and every other flake check, as `nix flake check` does (CI runs it as its own job)
[group('dev')]
flake-build:
    nix flake check --print-build-logs

# Start a new ADR from docs/adrs/template.md with the next number, and print how to finish it (ADR 0000)
[group('adr')]
adr-new title:
    @node scripts/adr.ts new {{quote(title)}}

# List ADRs (number, status, title); give a path to list only those that cover it; --verbose, --json
[group('adr')]
[no-cd]
[positional-arguments]
adr-list *args:
    @node {{quote(justfile_directory() / "scripts/adr.ts")}} list "$@"

# The steps `just check` runs, in this order; `just-check` fails when a check is missing here.
check_steps := "fmt-check lint-check test script-type-check cli-check lock-check spec-check adr-check docs-check just-check deps-check secrets-check suppress-check actions-check release-check"

# Run every check in a fixed order; stop at the first failure and name it
[group('check')]
check: (run-steps "adr-check")

# Run every check as `just check` does, but let Proposed ADRs through for review (the pre-push hook; CI refuses them)
[group('check')]
push-check: (run-steps "adr-check --allow-proposed")

# `adr` is the adr-check command to run in place of the plain one.
[private]
run-steps adr:
    #!/usr/bin/env bash
    set -uo pipefail
    for step in {{check_steps}}; do
        command=("$step")
        if [ "$step" = adr-check ]; then command=({{adr}}); fi
        echo "==> $step"
        if ! {{quote(just_executable())}} --justfile {{quote(justfile())}} "${command[@]}"; then
            echo "check failed: $step" >&2
            exit 1
        fi
    done
    echo "check: all passed"

# Check that the Rust code is formatted (rustfmt); `just fmt` fixes it
[group('check')]
fmt-check:
    cargo fmt --check

# Lint the Rust code with clippy and the lints in Cargo.toml; every warning is an error
[group('check')]
lint-check:
    cargo clippy --locked --quiet --all-targets -- -D warnings

# Type-check the repo scripts in scripts/ with tsc (tools from pnpm-lock.yaml, installed without install scripts)
[group('check')]
script-type-check:
    pnpm install --frozen-lockfile --ignore-scripts --silent
    pnpm exec tsc --noEmit -p scripts

# Run clerical against itself with clerical.toml (ADR 0009)
[group('check')]
cli-check: debug-build
    target/debug/clerical check --config clerical.toml -- target/debug/clerical

# Check that Cargo.lock and flake.lock are committed and up to date (script-type-check covers pnpm-lock.yaml)
[group('check')]
lock-check:
    git ls-files --error-unmatch Cargo.lock flake.lock pnpm-lock.yaml >/dev/null
    cargo metadata --locked --format-version 1 >/dev/null
    nix flake metadata --no-update-lock-file . >/dev/null

# Validate every OpenSpec spec and change, and fail on an open change whose tasks are all ticked (archive it)
[group('check')]
spec-check:
    openspec validate --all --strict
    node scripts/check/spec.ts

# Check every ADR against ADR 0000; --allow-proposed (the git hooks) lets a Proposed record through, which CI refuses
[group('adr')]
[group('check')]
[positional-arguments]
adr-check *flags:
    JUST_EXECUTABLE={{quote(just_executable())}} node scripts/adr.ts check "$@"

# Check the documents, their links and anchors, and that .github/CODEOWNERS has no default owner (ADR 0003)
[group('check')]
docs-check:
    node scripts/check/docs.ts

# Check that every recipe has a doc comment and a group, is named noun-verb (ADR 0004), and that check runs every check
[group('check')]
just-check:
    JUST_EXECUTABLE={{quote(just_executable())}} node scripts/check/just.ts

# Check dependencies for known advisories, licences, bans and sources (cargo-deny, deny.toml) and with pnpm audit
[group('check')]
deps-check:
    cargo deny --locked check --deny warnings
    pnpm audit

# Scan the commits, the staged and the unstaged changes for secrets (gitleaks); a secret that was committed must be revoked
[group('check')]
secrets-check:
    gitleaks git --config .gitleaks.toml --redact --no-banner --log-level warn --verbose .
    gitleaks git --pre-commit --staged --config .gitleaks.toml --redact --no-banner --log-level warn --verbose .
    gitleaks git --pre-commit --config .gitleaks.toml --redact --no-banner --log-level warn --verbose .

# Check that every suppression marker and deny.toml exception gives a reason (clippy checks Rust's in lint-check)
[group('check')]
suppress-check:
    node scripts/check/suppress.ts

# Check the GitHub workflows: zizmor (pedantic), allowed actions pinned to a commit hash, steps that only run recipes
[group('check')]
actions-check:
    zizmor --offline --persona pedantic --no-progress .github/workflows .github/dependabot.yml
    node scripts/check/actions.ts

# Check that the version in Cargo.toml has its section in CHANGELOG.md (ADR 0010)
[group('check')]
release-check:
    node scripts/release.ts check

# Build what a release puts on npm and PyPI into dist/: a binary for each platform, packed (ADR 0010)
[group('release')]
dist-build:
    node scripts/dist.ts build

# Install the packages of dist-build for this platform, let each check itself, and pack the crate (CI, its own job)
[group('release')]
dist-verify: dist-build
    node scripts/dist.ts check

# Show where this version would be published; only with --publish do it (the release workflow, on a tag)
[group('release')]
[positional-arguments]
release-publish *flags: dist-build
    node scripts/release.ts publish "$@"
