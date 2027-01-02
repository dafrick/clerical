## 1. Repo

- [x] 1.1 Extract `modules/clerical` with its history; verify `git log` shows its commits
- [x] 1.2 Add the flake (package, overlay, dev shell); verify `nix flake check` passes and a second flake can use both
- [x] 1.3 Add the recipes, checks and hooks with their tests; verify `just push-check` passes
- [x] 1.4 Add the workflows, CODEOWNERS and templates; verify `just actions-check` passes

## 2. Rules

- [x] 2.1 Split the rules by area, each next to its check; verify `clerical rules --full --json` is unchanged but for
  the source link of the rules from herdr-voice ADR 0004
- [x] 2.2 Put the faults in one table and test that every rule has one; verify the test fails without a rule's row

## 3. Records and docs

- [x] 3.1 Carry over ADRs 0000 to 0004, 0006 and 0008, and propose 0009 and 0010
- [x] 3.2 Write README, CONTRIBUTING, AGENTS, SECURITY and CHANGELOG
- [x] 3.3 The owner decides ADR 0009 and ADR 0010

## 4. Publish

- [x] 4.1 Create the GitHub repo and apply the settings in design 7
- [x] 4.2 Merge with CI green, tag `v0.1.0` and approve the release (the release approved was `v0.1.1`: npm refused the
  name in `v0.1.0`)
- [x] 4.3 Archive this change
