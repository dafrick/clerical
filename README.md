<h1 align="center">clerical</h1>

<p align="center">
  <a href="https://github.com/dafrick/clerical/actions/workflows/ci.yml?query=branch%3Amain"><img src="https://img.shields.io/github/actions/workflow/status/dafrick/clerical/ci.yml?branch=main&label=CI" alt="CI status on main" /></a>
  <img src="https://img.shields.io/badge/platform-Linux%20%7C%20macOS-informational" alt="platforms: Linux and macOS" />
  <a href="https://github.com/dafrick/clerical/blob/main/LICENSE"><img src="https://img.shields.io/github/license/dafrick/clerical" alt="license: Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#what-it-checks">What it checks</a> · <a href="#install">Install</a> · <a href="#use-it">Use it</a> · <a href="#config">Config</a> · <a href="#docs">Docs</a>
</p>

---

# Is your command-line tool good for people and agents?

**clerical runs your tool and checks it against [clig.dev](https://clig.dev), the guide to command lines for people, and
[AXI](https://axi.md), ten principles for command lines that agents use.** It works with a tool in any language.

## What it checks

| A good command-line tool | clig.dev | AXI | clerical |
|---|---|---|---|
| **Exit codes** |  |  |  |
| Success exits 0 | [Basics](https://clig.dev/#the-basics) | 6. Structured errors & exit codes | ✅ `exit.success` |
| An unknown flag exits 2 |  | 6. Structured errors & exit codes | ✅ `exit.unknown-flag` |
| **Output** |  |  |  |
| Data goes to stdout | [Basics](https://clig.dev/#the-basics) | 6. Structured errors & exit codes | ✅ `out.stdout-data` |
| `--json` prints valid JSON | [Output](https://clig.dev/#output) |  | ✅ `out.json-valid` |
| Piped output is [TOON](https://toonformat.dev), which costs agents fewer tokens |  | 1. Token-efficient output | ✅ `out.toon-valid` |
| No color when piped or with `NO_COLOR` | [Output](https://clig.dev/#output) |  | ✅ `out.no-ansi` |
| A closed pipe (`\| head`) is not an error |  |  | ✅ `out.closed-pipe` |
| **Errors and input** |  |  |  |
| Errors say what failed, in a fixed format ¹ | [Errors](https://clig.dev/#errors) | 6. Structured errors & exit codes | ✅ `err.structured` |
| Never stops to ask a question ¹ | [Interactivity](https://clig.dev/#interactivity) | 6. Structured errors & exit codes | ✅ `input.no-prompt` |
| **Finding your way** |  |  |  |
| Every subcommand has `--help` with examples | [Help](https://clig.dev/#help) | 10. Consistent way to get help | ✅ `help.example` |
| The bare command shows where things stand ¹ | [Help](https://clig.dev/#help) | 8. Content first | ✅ `home.bare-run` |
| **Lists** |  |  |  |
| A few fields per item, more with `--fields` |  | 2. Minimal default schemas | ✅ `list.fields` |
| Long text is cut, `--full` shows it all |  | 3. Content truncation | ✅ `list.truncate` |
| The total is included |  | 4. Pre-computed aggregates | ✅ `list.totals` |
| An empty list says "0 results" |  | 5. Definitive empty states | ✅ `list.empty-state` |
| **Cleaning up** |  |  |  |
| No process is left running |  |  | ✅ `proc.no-leftover` |

An empty cell means that guide doesn't ask for it.

¹ Here the two guides differ, and clerical picks what works for both people and agents:

| | clig.dev | AXI | clerical wants |
|---|---|---|---|
| Errors | on stderr | on stdout, structured | both: structured on stdout, one line on stderr |
| Questions | fine in a terminal | never | never |
| The bare command | short help | live data | a status view, not the help |

### Not checked yet

| A good command-line tool | clig.dev | AXI | clerical |
|---|---|---|---|
| An unknown flag's error names the valid ones | [Help](https://clig.dev/#help) | 6. Structured errors & exit codes | [planned](https://github.com/dafrick/clerical/issues/2) |
| `--version` prints just the version, fast | [Arguments](https://clig.dev/#arguments-and-flags) | 10. Consistent way to get help | [planned](https://github.com/dafrick/clerical/issues/5) |
| `--json` carries no hints, only data |  |  | [planned](https://github.com/dafrick/clerical/issues/3) |
| Suggests what to run next | [Output](https://clig.dev/#output) | 9. Contextual disclosure | no |
| Shows the state of things without a second call | [Output](https://clig.dev/#output) | 4. Pre-computed aggregates | no |
| Running a command twice does no harm | [Robustness](https://clig.dev/#robustness-guidelines) | 6. Structured errors & exit codes | no |
| Asks for a flag like `--force` before doing damage | [Arguments](https://clig.dev/#arguments-and-flags) |  | no |
| Flags have full names, and the usual ones | [Arguments](https://clig.dev/#arguments-and-flags) |  | no |
| Takes no secrets in flags or environment variables | [Arguments](https://clig.dev/#arguments-and-flags), [Environment](https://clig.dev/#environment-variables) |  | no |
| Responds at once and shows progress | [Robustness](https://clig.dev/#robustness-guidelines) |  | no |
| Ctrl-C stops it right away | [Signals](https://clig.dev/#signals) |  | no |
| Settings are where people expect them | [Configuration](https://clig.dev/#configuration) |  | no |
| Tells agents about itself when a session starts |  | 7. Ambient context | no |
| Good docs, names, packaging and upgrades; no tracking without consent | [Documentation](https://clig.dev/#documentation), [Naming](https://clig.dev/#naming), [Distribution](https://clig.dev/#distribution), [Future-proofing](https://clig.dev/#future-proofing), [Analytics](https://clig.dev/#analytics) |  | no |

These are the main points, not every line of both guides. Much of it needs a person to judge. Think a program could check it? [Add the rule](CONTRIBUTING.md#adding-a-rule), or
[ask for it](https://github.com/dafrick/clerical/issues/new/choose).

## Install

| With | Try it | Add it to a project |
|---|---|---|
| Node | `npx @dafrick/clerical` | `npm install --save-dev --save-exact @dafrick/clerical` |
| Python | `uvx clerical` | `pip install clerical==0.1.1` |
| Rust | | `cargo install --locked clerical@0.1.1` |
| Nix | `nix run github:dafrick/clerical/v0.1.1` | as a flake input, below |

The command is `clerical` with each of them. On npm, `clerical-check` is the same package under a name without a scope: install one of
them, not both.

It runs on Linux and on macOS 15 or later, not on Windows. Pin the version: a new one can add rules, and then a check that passed can
fail. The [change log](CHANGELOG.md) names every new rule.

<details>
<summary>Nix flake input</summary>

```nix
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
  inputs.clerical.url = "github:dafrick/clerical/v0.1.1";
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

</details>

## Use it

1. List the commands clerical may run in `clerical.toml`. It runs them for real and many times, so list only safe ones:

   ```toml
   [[command]]
   args = ["status"]

   [[command]]
   args = ["send"]
   needs_args = true     # checks only its --help and what it does with an unknown flag
   ```

2. Check your tool, here and in your CI:

   ```console
   $ clerical check --config clerical.toml -- mytool
     list.totals  mytool items  --json has no total: no number at /total
   1 failure in 16 rules for mytool
   Next:
     clerical rules list.totals --fields id,summary,source --full
   ```

3. Fix what it finds. If you disagree with a rule, turn it off with a reason:

   ```toml
   [off]
   "home.bare-run" = "the home view comes with version 2"
   ```

It exits 0 when every rule passes, 1 when one fails or it can't use the config or your tool, and 2 when clerical itself
was called wrongly. For scripts, `--json`
is the stable format.

## Config

To check lists too, say which commands print them and where the items are:

```toml
[[list]]
args = ["items"]                  # prints a list with items in it
empty_args = ["items", "none"]    # prints an empty one
items = "/items"                  # where the list is in the --json output
total = "/total"                  # and the total
fields = ["id", "title"]          # fields to ask for with --fields
```

<details>
<summary>Every setting</summary>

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

</details>

<details>
<summary>How it runs your tool, and its limits</summary>

- **What it runs:** the bare command and each listed subcommand, with `--help`, with `--json`, and with a flag that does
  not exist; lists also with `--fields` and `--full`. It adds these after the words you give behind `--`.
- **How often:** each different run once without a terminal and, where a rule needs it, once in a pseudo-terminal with
  `NO_COLOR=1`. A run that does not end before the timeout fails `input.no-prompt`.
- **Closed pipe:** the bare command, each subcommand and each `--help` run once more with an output nobody reads. Exit 0
  is the best way to stop then, as it also suits scripts with `pipefail`. A hang there fails `out.closed-pipe`.
- **Prompts:** stdin is open but empty, and the pseudo-terminal is the run's controlling terminal, so a prompt hangs even
  when it asks on `/dev/tty`, as password prompts do.
- **Leftovers:** after the checks it runs your `teardown`, then looks for processes still running from any run, fails
  `proc.no-leftover` for them and stops them. It cannot find one that started a new session and cleared its
  environment, or one that a service manager such as systemd started; your teardown must stop those.
- **On macOS:** `proc.no-leftover` needs Linux and fails with "unsupported platform". Turn it off there with a reason.

</details>

clerical runs your tool as you. Read a config before you run it, as you would a script.

## Docs

- Changing the code or adding a rule: [CONTRIBUTING.md](CONTRIBUTING.md).
- Why the rules are what they are: [`docs/adrs/`](docs/adrs/).
- Reporting a security problem: [SECURITY.md](SECURITY.md).

clerical is independent of both guides; their authors neither made nor endorsed it. It began as a part of
[herdr-voice](https://github.com/dafrick/herdr-voice).
