## 1. clerical's own output

- [ ] 1.1 Write the tests in `tests/cli.rs`: stdout closed, stderr closed and both, for the home view, `--help`,
  `--version`, `rules` (TOON and JSON), a usage error, a config error, and a check that passes and one that fails; and a
  full disk. Verify they fail with exit 101
- [ ] 1.2 Print everything through the two functions in `src/output.rs`; verify the tests pass
- [ ] 1.3 Turn on clippy's `print_stdout` and `print_stderr`; verify `just lint-check` fails on a `println!` and passes
  without

## 2. The run

- [ ] 2.1 Add the closed pipe to `Spec` and the signal to `Outcome`; verify `just test` still passes

## 3. The rule

- [ ] 3.1 Add the fixture's four faults (message, exit code, hang, only `--help`) and their rows in `faults!`; verify
  `just test` fails on them
- [ ] 3.2 Add `out.closed-pipe` and its comparison of stderr, with unit tests for that, and let `input.no-prompt` skip
  its runs; verify each fault fails only the new rule
- [ ] 3.3 Test each way to pass, a command that fails anyway, and clerical started with SIGPIPE ignored; verify
  `just test` passes
- [ ] 3.4 Verify `just cli-check` passes, and fails with the rule but without 1.2

## 4. Docs

- [ ] 4.1 Name the rule in the change log, move it to the README's table of what clerical checks, and add the closed
  pipe to how clerical runs a tool; verify `just docs-check` passes

## 5. Finish

- [ ] 5.1 ADR 0012 is Accepted by the owner; verify `just check` and CI pass, with the macOS job
- [ ] 5.2 Archive this change, in a pull request of its own
