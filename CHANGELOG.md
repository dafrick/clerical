# Changelog

What each release changes for the projects that use clerical. A rule that is new or stricter is named, because it can
make a check fail that passed before (ADR 0010).

## Unreleased

- New rule `version.bare`: `--version` must exit 0 and print only the version number, with nothing on stderr. Where `-V`
  shows the version too, it must print the same. Most tools print their name as well and will fail.
- clerical's own `--version` and `-V` print only the number, `X.Y.Z` instead of `clerical X.Y.Z`. Change a script that
  reads the old text.

## 0.1.1

On npm, clerical is `@dafrick/clerical`, and the same package as `clerical-check`: npm refuses the plain name. Nothing
else changed, and no rule. This is the first version on npm, PyPI and GitHub; 0.1.0 is only on crates.io.

## 0.1.0

The first release from clerical's own repository. It checks a command-line tool with 15 rules: exit codes, `--json` and
TOON output, structured errors, help with examples, the home view, lists, no prompts and no processes left behind.
`clerical rules` lists them.

- Install it from crates.io, npm or PyPI, all as `clerical`, or use it as a flake input: `packages.<system>.default` or
  `overlays.default`.
- The rules, the config and the output are the same as in the herdr-voice module this came from, except for the source
  link of the rules that came from its ADR 0004, which now points to ADR 0008 here.
- `proc.no-leftover` needs Linux; on other systems, turn it off with a reason.
