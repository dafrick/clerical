## Context

ADR 0014 decides what `--version` prints. This is how clerical checks it. A prototype of the rule was run on 19 installed
tools and on small scripts, one for each case below. 4 of the 19 tools passed. 14 failed because they print more than the
number, and 1 because it has no `--version`. None failed for its `-V`.

## Decisions

1. **A version number is one word that starts with a digit.** One `v` may come before it, and after it only letters,
   digits and `. - + _ ~ !` may follow. This takes `1.2.0-rc.1+build.5`, `v1.2.0`, `1.2`, `2026.12.16`, `1.2.0rc1`,
   `1.2.dev3+gabc` and `692`; some tools do count releases with a single number. It refuses `tool 1.2.0`, `tool-1.2.0`,
   `1.2.0 (abc)`, `dev` and color codes.
   - By mistake it lets through other words that start with a digit, such as `3rd`, or a commit hash like `4f2a91c`. A
     tool that prints hashes passes or fails by the hash's first character.
   - Not semver only: many tools use another scheme. Not a pattern in the config: one more key, for a case nobody has.
     A tool that needs something else turns the rule off, with a reason.
2. **One line, exactly.** The newline at the end may be missing. A space or an empty line is more than the number, and
   fails.
3. **stderr must be empty on `--version`.** The ADR says "and nothing else", and agents often read both streams as one,
   so a notice there is text around the number again. The cost: a shell or Perl script warns on stderr when the machine's
   language setting is broken, and then fails. The message shows what was printed, so the cause is easy to see.
4. **`-V` is judged only when it shows the version.** That is when it exits 0 and everything it prints, on stdout and
   stderr together, is one line with the number from `--version` in it, not as part of a longer number. Then stdout must
   be the same as for `--version`, and stderr empty. Any other `-V` passes:

   | `-V` does this | Result |
   |---|---|
   | exits with an error: not a flag, or it needs a value | passes |
   | prints nothing, the help or a status | passes |
   | prints `1.2.0`, like `--version` | passes |
   | prints `tool 1.2.0`, or the number on stderr | fails |
   | prints the version and more lines | passes, a miss |
   | prints another number, such as an old version | passes, a miss |

   The exit code alone is not enough: one of the 19 tools answers `-V` with its help and exits 0. The one-line limit is
   there because a help text often has the version in its first line. What remains is a tool that answers `-V` with a
   one-line status that holds its version.
5. **`-V` runs only when `--version` passes.** Before that there is no number to look for. A tool that has both wrong
   sees the `-V` failure after it fixes `--version`.
6. **Only the bare command is asked,** without a terminal, like most rules. `-V` runs there because the bare command runs
   anyway.
7. **A run that hangs fails `input.no-prompt`,** not this rule, as everywhere. That includes `-V`, whatever it means to
   the tool: no run may wait for input. So the rule goes before `input.no-prompt` in `RULES`.
8. **clerical prints its own number** where it handles clap's `DisplayVersion`, which always puts the name first. This
   covers `--version` and `-V`. With that, the prototype passes its own checks.
9. **The source is AXI, principle 10,** which asks for the bare version. ADR 0014 says where clerical differs.

## Risks / Trade-offs

- Most tools fail this rule at first. The change log names it, and a project can turn it off with a reason.
- A script that expects `clerical X.Y.Z` breaks. The change log says so.
