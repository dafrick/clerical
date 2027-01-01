# clerical

**Checks a command-line tool against [clig.dev](https://clig.dev) and [AXI](https://axi.md).**

clig.dev is the best-known guide to command-line tools that work well for people. AXI is a set of ten principles for
tools that work well for AI agents. Both are advice you read. clerical turns the parts a program can check into
15 rules: it runs your tool, watches what it does, and fails your build when a rule is broken.

```console
$ clerical check --config clerical.toml -- mytool
  exit.unknown-flag  mytool         exited 1 with --clerical-no-such-flag; an unknown flag must exit 2
  exit.unknown-flag  mytool status  exited 1 with --clerical-no-such-flag; an unknown flag must exit 2
  exit.unknown-flag  mytool items   exited 1 with --clerical-no-such-flag; an unknown flag must exit 2
3 failures in 15 rules for mytool
Next:
  clerical rules exit.unknown-flag --fields id,summary,source --full
```

Your tool can be written in any language: clerical only sees its output, exit codes and processes.

## Quick start

1. Install it, or run it without installing:

   ```sh
   npx clerical --help                # Node     npm install --save-dev clerical
   uvx clerical --help                # Python   pip install clerical
   cargo install --locked clerical    # Rust
   nix run github:dafrick/clerical/v0.1.0 -- --help
   ```

   It runs on Linux and macOS, on x86-64 and ARM. There is no Windows version.

2. Tell it which commands it may run, in `clerical.toml`. List only ones that are safe to run many times:

   ```toml
   [[command]]
   args = ["status"]

   [[command]]
   args = ["send"]
   needs_args = true     # only its --help and its handling of an unknown flag are checked
   ```

3. Check your tool:

   ```sh
   clerical check --config clerical.toml -- mytool
   ```

4. Add that line to your CI. It exits 0 when every rule passes and 1 when one fails.

If you disagree with a rule, turn it off [in the config](#config) with a reason.

## What it checks

clerical covers what shows from outside when a tool runs. Whether help is clear or a default is sensible is still for
you to judge. `clerical rules` lists every rule.

### AXI

| Principle | Covered | Rules | Left to you |
|---|---|---|---|
| 1. Token-efficient output | yes | `out.toon-valid` | |
| 2. Minimal default schemas | yes | `list.fields` | |
| 3. Content truncation | in lists | `list.truncate` | detail views |
| 4. Pre-computed aggregates | totals | `list.totals` | statuses that save a second call |
| 5. Definitive empty states | yes | `list.empty-state` | |
| 6. Structured errors and exit codes | mostly | `err.structured`, `exit.unknown-flag`, `input.no-prompt` | naming the valid flags ([planned](https://github.com/dafrick/clerical/issues/2)), changes that are safe to repeat |
| 7. Ambient context | no | | session hooks, a skill |
| 8. Content first | mostly | `home.bare-run` | whether the home view shows live data |
| 9. Contextual disclosure | no | | useful next steps |
| 10. Consistent way to get help | mostly | `help.example` | a fast, bare `--version` ([planned](https://github.com/dafrick/clerical/issues/5)) |

### clig.dev

| Section | Rules | What they check |
|---|---|---|
| The Basics | `exit.success`, `out.stdout-data` | success exits 0; data goes to stdout |
| Help | `help.example` | `--help` works on every subcommand and has examples |
| Output | `out.json-valid`, `out.no-ansi` | `--json` prints valid JSON; no color without a terminal or with `NO_COLOR` |
| Interactivity | `input.no-prompt` | nothing waits for input |

No rule comes from the other sections yet: Errors, Arguments and flags, Subcommands, Robustness, Signals, Configuration,
Environment variables, Documentation, Future-proofing, Naming, Distribution and Analytics. Much of that needs a person to
judge; the rest could become [new rules](CONTRIBUTING.md#adding-a-rule).

### Where the two disagree

Some answers had to be chosen, always so that an agent can use the tool:

| Question | clig.dev | AXI | clerical |
|---|---|---|---|
| Where do errors go? | stderr | stdout, structured | both: structured on stdout, one line on stderr |
| What does the bare command show? | short help | live data | a home view, not the help |
| May it prompt? | yes, in a terminal | no | no, never |

clerical adds one rule of its own: `proc.no-leftover`, no process is still running once your tool is done. The
reasoning is in [ADR 0008](docs/adrs/0008-follow-clig-dev-with-axi-on-top.md#decision).

clerical is an independent project, not made or endorsed by the authors of either guide.

## Use it in your project

Pin an exact version. A new version can add rules, so an update can fail a check that passed before;
[CHANGELOG.md](CHANGELOG.md) names every new rule.

- **npm:** `npm install --save-dev --save-exact clerical`
- **PyPI:** `clerical==0.1.0` in your development dependencies
- **Nix:** as a flake input

```nix
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
  inputs.clerical.url = "github:dafrick/clerical/v0.1.0";
  inputs.clerical.inputs.nixpkgs.follows = "nixpkgs";

  outputs = { nixpkgs, clerical, ... }:
    let pkgs = nixpkgs.legacyPackages.x86_64-linux; in {
      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = [ clerical.packages.x86_64-linux.default ];
      };
    };
}
```

`overlays.default` adds `pkgs.clerical`, if you prefer an overlay.

## Config

A TOML file. Keys without a default are required in their table; unknown keys are an error.

```toml
timeout = 5                                # seconds a run may take (default 5; more than 0, at most 300)
teardown = ["mytool", "service", "stop"]   # runs once, after the checks

[[command]]                                # a subcommand clerical may run: read-only, or
args = ["status"]                          # safe because its args include --dry-run

[[command]]
args = ["send"]
needs_args = true                          # only --help and the unknown flag are checked

[[list]]                                   # a command that prints a list
args = ["session", "list"]                 # must give a list with items
empty_args = ["session", "list", "--since", "2999-01-01"]   # gives an empty list
items = "/sessions"                        # JSON pointer to the list in --json output ("" for a root array)
total = "/total"                           # JSON pointer to the total in --json output
fields = ["id", "text"]                    # asked for with --fields; every item must have them
long_args = ["session", "list"]            # gives long text (default: args)
max_fields = 5                             # most fields per item by default (default 5)
max_text = 100                             # longest text by default, in characters (default 100)
empty_text = "0 results"                   # what an empty list must say (default "0 results")

[off]                                      # rules turned off, each with a reason
"home.bare-run" = "the placeholder has no home view yet"
```

The bare command is always checked. Leave out `[[list]]` if your tool prints no lists: the `list.*` rules then have
nothing to check.

## Output and exit codes

clerical follows the rules it checks. In a terminal it prints text, otherwise [TOON](https://toonformat.dev), and with
`--json` JSON, which is the stable format for scripts.

| Exit code | Meaning |
|---|---|
| 0 | every rule that is on passed |
| 1 | a rule failed, or the config or the command could not be used |
| 2 | clerical was called wrongly |

Each failure has a `rule`, a `command` and a `message`. `--fields` adds `level` and `source`; `--full` stops long messages
being cut.

## How it runs your tool

- **What it runs:** the bare command and each listed subcommand, with `--help`, with `--json`, and with a flag that does
  not exist; lists also with `--fields` and `--full`. It adds these after the words you give behind `--`.
- **How often:** each different run once without a terminal and, where a rule needs it, once in a pseudo-terminal with
  `NO_COLOR=1`. A run that does not end before the timeout fails `input.no-prompt`.
- **Prompts:** stdin is open but empty, and the pseudo-terminal is the run's controlling terminal, so a prompt hangs even
  when it asks on `/dev/tty`, as password prompts do.
- **Leftovers:** after the checks it runs your `teardown`, then looks for processes still running from any run, fails
  `proc.no-leftover` for them and stops them. It cannot find one that started a new session and cleared its
  environment, or one that a service manager such as systemd started; your teardown must stop those.
- **On macOS:** `proc.no-leftover` needs Linux and fails with "unsupported platform". Turn it off there with a reason.

clerical runs your tool for real, as you. Read a config before you run it, as you would a script.

## More

- Work on clerical, or add a rule: [CONTRIBUTING.md](CONTRIBUTING.md).
- Ask for a rule: open an issue with the "New rule" template.
- Why it is the way it is: [`docs/adrs/`](docs/adrs/).
- Report a security problem: [SECURITY.md](SECURITY.md).
- Licence: [Apache-2.0](LICENSE). clerical began as a module of [herdr-voice](https://github.com/dafrick/herdr-voice).
