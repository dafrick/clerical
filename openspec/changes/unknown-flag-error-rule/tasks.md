## 1. Read the flags of a help text

- [ ] 1.1 Write the reader in `src/flags.rs`; verify with unit tests on a made-up help in the layout of each parser and
  trap in the design, each with the exact flags expected
- [ ] 1.2 Find whole flags in an error; verify with unit tests for `--jsonl`, punctuation, line breaks, and escapes in
  TOON and JSON

## 2. The rule

- [ ] 2.1 Teach the fixture's help to define its flags, with a mention, an example and another command's flag as traps,
  and its error to list them; verify the fixture passes every rule
- [ ] 2.2 Add faults to the fixture and `faults!`: the unknown flag not named, one flag missing, a longer flag in its
  place, and the list missing only with `--json`; verify the tests fail
- [ ] 2.3 Add `err.unknown-flag` and list it in `RULES`; verify `just test` fails only for clerical's own check

## 3. clerical itself

- [ ] 3.1 List the flags of the command in question in clerical's own error; verify with a test for each scenario in the
  `cli` spec and with `just cli-check`

## 4. Documents

- [ ] 4.1 Name the rule in the change log, move it to the README's table of what clerical checks, and say there how
  clerical reads a help text; verify `just docs-check`

## 5. Finish

- [ ] 5.1 Archive this change
