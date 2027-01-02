## Context

[ADR 0013](../../../docs/adrs/0013-unknown-flag-errors-list-the-valid-flags.md) decides what the error must hold. This is
how clerical finds out. The hard part is that a help text is written for people: it defines flags, and it also mentions
them in descriptions, examples and usage lines.

Everything below was tried with a throwaway script on 77 help texts of real tools, and on small test programs, built for
this, with clap, argparse, click, cobra, Go's `flag`, commander and yargs. Each test program had hidden flags, aliases and
mentions of flags that don't exist.

## Decisions

### 1. What is a definition

A flag counts when a line **starts** with it and the line looks like an entry of a list:

- **The entry.** One or more names (`-o, --out`, `--out, -o`, `-o|--out`, `--a / --no-a`), each with an optional value
  (`<FILE>`, `=FILE`, `[=WHEN]`, `{a,b}`, `FILE`), then two spaces or the end of the line. If there is no gap and no
  value-like word, it is prose and doesn't count: `--glob is used`. Without a gap, a value in plain lower case, as in
  `-n int`, needs a deeper next line, which holds the description.
- **The indent.** A line indented more than four columns deeper than the last entry, or as deep as its description, is
  part of the description. Four columns are allowed because many parsers indent a flag without a short name that much.
- **The neighbours.** It doesn't count right below a line of text with the same indent, as it is then a wrapped sentence,
  nor after a line that ends with `\`.
- **The section.** It doesn't count under a heading that starts with "Example", below a command in a list of commands, or
  under a heading that names another listed command ("add options:").

Usage lines need no rule of their own: they start with the command's name or a bracket. Skipping the whole usage section
would be wrong, as Go's `flag` prints its definitions there.

Result: 2,501 entries in 67 of the 77 texts. I read the accepted lines of about 20 of them, the irregular ones first, and
the odd-looking lines of the rest: no mention was taken for a definition. Some lines hold several flags without commas;
they count as one flag, so that is a miss. In the test programs the script found every visible flag but one, and nothing
else. The missed flag had a plain lower-case value and no description.

What it misses: flags shown only in a usage line, in Markdown, with a single space before the description, with color
codes, or after an examples section in the same column.

Alternatives: every `--word` in the help, which takes each mention for a flag; and only a section called "Options", which
misses many real headings ("Output options", "Global Flags") and still needs the rules above for wrapped lines.

### 2. Which names count

- **Several names** are one flag; one of them in the error is enough. This covers aliases, and `--[no-]color`, which is
  read as `--color` and `--no-color`.
- **Short-only flags** (`-q`) count like the others: the ADR says every flag.
- **One dash or two** is the same flag when comparing: Go's `flag` takes both, and reports `--nope` as `-nope`.
- **Placeholders** such as `--no-OPTION` are not flags.
- **Flags of a parent command** count when the subcommand's own help shows them and the main help doesn't.
- **Hidden flags** aren't in the help, so clerical can't know them. Neither are aliases that only a description names.

### 3. Which flags may be left out

- `--help` and `--version`, with their other names, and `-h` and `-V` alone.
- For a subcommand, every flag the main help defines, including those it shows below a command. A flag is the same when a
  long name matches. A short name decides only when there is no long one, as `-f` can mean two things.
- **For the bare command, only `--help` and `--version`.** Its own help is the main help, so the ADR's exception, read word
  for word, would leave nothing to list, and the rule would check nothing in a tool without subcommands. The reason for
  the exception is "flags that work everywhere", and here nothing shows which ones do.

If the command's help or the main help exits non-zero or times out, only the unknown flag's name is judged. Without the
main help, a global flag would look like one of the command's own.

### 4. Finding flags in the error

stdout is parsed as TOON or JSON, and flags are looked for in every string in it: keys, values and list items, in any
field. Parsing first undoes all quoting and escapes. Flags are cut out of the text with the same code as in the help and
compared as a whole, so `--jsonl` and `--no-json` are not `--json`, while `--json=<V>`, `[--json]`, `"--json"` and
`--json.` are. A name broken at a hyphen at the end of a line is joined again.

Names without dashes (`json, full`) don't count: the reader would have to guess the dashes.

When stdout holds no structured error, `err.structured` already fails, so this rule stays silent, as it does for a run
that exits 0 or times out. One mistake then gives one failure.

### 5. Another error first

Some parsers report a missing argument before the unknown flag: argparse, commander and yargs did in the test, clap, click
and cobra did not. For a command with `needs_args`, the error then doesn't name the flag, and the rule **fails**. The ADR
says the error must name it, and an agent that made both mistakes needs two more tries. clerical can't tell this case from
an error that just doesn't name the flag. The message says that the unknown flag must be named even when something else is
missing too.

### 6. clerical's own error

clap's error says which flag was unknown, but not which command it was given to. Parsing the same arguments again with
clap's `ignore_errors` gives the subcommand clap had reached. The flags then come from clap's definition of that command,
which includes the global ones. This gave the right command in 15 trials, such as `check --config rules --nope` and
`--nope rules`. Looking for subcommand names among the arguments got the second one wrong.

The error gets a new field `flags`, a list such as `--config <FILE>`, only when the unknown argument is a flag. In a
terminal it is one more line. stderr stays one line.

## Risks / Trade-offs

- **A false alarm is still possible** when a help has a line that looks like an entry but is not one, such as a section of
  removed flags. The project can turn the rule off with a reason.
- **A silent miss.** With a help clerical can't read, the rule passes without a list. The README says what it can read.
- **Most tools will fail at first**, as the ADR expects. None of the seven parsers prints a structured error by default.
