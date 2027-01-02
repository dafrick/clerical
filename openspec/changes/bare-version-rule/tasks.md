## 1. The rule

- [ ] 1.1 Teach the fixture `--version` and `-V`, with a fault for each way to fail: the name before the number, a second
      line, a notice on stderr, no such flag, exit 1, and the name only with `-V`; add a row for each to `faults!`; verify
      `just test` fails
- [ ] 1.2 Add `version.bare` in `src/rules/version.rs`, listed in `RULES` before `input.no-prompt`; verify each fault breaks
      only this rule and the fixture without a fault passes
- [ ] 1.3 Test the cases no fault covers, next to the rule: what is and isn't a version number, and each row of the `-V`
      table in the design; verify with `just test`
- [ ] 1.4 Test that a `--version` that hangs fails only `input.no-prompt`

## 2. clerical itself

- [ ] 2.1 Print only the number for `--version` and `-V` in `src/main.rs`, with a test in `tests/cli.rs`; verify
      `just cli-check` passes with no rule turned off
- [ ] 2.2 Expect the bare number in `scripts/dist.ts`; verify `just dist-verify` and `just flake-build` pass

## 3. Docs

- [ ] 3.1 Name the rule in the change log under `## Unreleased`, and say there that clerical's own `--version` now prints
      only the number
- [ ] 3.2 In the README, move the row from "Not checked yet" to "What it checks" without "fast", add `--version` and `-V`
      to what clerical runs, and correct the number of rules in the example; verify `docs-check` passes

## 4. Finish

- [ ] 4.1 Archive this change, in a pull request of its own
