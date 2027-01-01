# clerical

clerical checks that a command-line tool behaves well for people and agents: no prompts, the right exit codes,
data on stdout, valid `--json`, help with examples. Its rules come from [clig.dev](https://clig.dev) and the
[AXI principles](https://axi.md), with the conflicts between them settled by
[ADR 0008](docs/adrs/0008-follow-clig-dev-with-axi-on-top.md#decision).

## Quick start

In the project whose command you want to check, write a `clerical.toml` that lists what clerical may run
([Config](#config)), then:

```sh
nix run github:dafrick/clerical/v0.1.0 -- check --config clerical.toml -- mytool
```

Without Nix, `cargo install --locked --git https://github.com/dafrick/clerical --tag v0.1.0` builds it with the Rust
toolchain you have (edition 2024).

## Use it in another project

Pin a release as a flake input and put it in your development shell, so your checks and your CI run the same version:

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

`overlays.default` adds `pkgs.clerical` instead, if you prefer an overlay. Then make
`clerical check --config clerical.toml -- <your command>` one of your project's checks.

A new version may add or tighten rules, so your check can fail after an update: [CHANGELOG.md](CHANGELOG.md) names each
such rule. Fix your tool, or turn the rule off in the config with a reason.

## Usage

```sh
clerical check --config clerical.toml -- mytool
clerical check --config clerical.toml --json -- ./target/debug/mytool --verbose
clerical rules               # every rule: ID, level, summary
```

`clerical --help` and `clerical <command> --help` show every flag. The words after `--` are the command; clerical
adds its arguments after them.

`check` runs the command many times: bare, with `--help`, `--json`, an unknown flag, and each subcommand the
config lists. It runs each once without a terminal (stdin is an open, empty pipe, so a command that waits for
input hangs until the timeout) and, where a rule needs it, once in a pseudo-terminal with `NO_COLOR=1`. Every
run starts in a new session; in a pseudo-terminal, that terminal is its controlling terminal, so a prompt on
`/dev/tty` (as password prompts do) hangs too. Any run that does not end before the timeout fails
`input.no-prompt`, whichever rule made it. Every run gets `TERM=xterm-256color` and no other color variables.

After the checks it runs the teardown, then fails `proc.no-leftover` for any process still running from a run:
one in a run's session or process group, or one that carries the run's marker variable (`CLERICAL_RUN`). It
then stops them. Limits: a process that leaves the session and clears its environment (a double fork into a
new session with `env -i`), or one that a service manager such as systemd starts, is not found; the teardown
must stop those. Finding processes reads `/proc`, so on other systems
the rule fails with "unsupported platform"; turn it off there with a reason.

### Output and exit codes

clerical follows the rules it checks. In a terminal it prints text; otherwise TOON; with `--json`, JSON (the
stable format). The failures are a list with `rule`, `command` and `message` by default; `--fields` adds `level`
and `source`, and `--full` stops long messages being cut. With failures, the output also has an `error` field
and stderr has one line. An error has `message` and `hint`, and `detail` when there is more (for a usage error,
clap's tip and usage lines). It exits 0 when every rule that is on passed, 1 when one failed or the config or the
command could not be used, and 2 for a usage error.

### Config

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

The bare command is always checked.

## Rules

Every rule left on blocks; there are no warnings. `clerical rules` lists them, and
`clerical rules --fields id,level,source --full` adds where each comes from (a clig.dev section, an
[AXI principle](https://axi.md) by its number, or ADR 0008).

A rule is missing? Open an issue with the "New rule" template, or add it: [CONTRIBUTING.md](CONTRIBUTING.md#adding-a-rule).

## More

- Work on clerical: [CONTRIBUTING.md](CONTRIBUTING.md).
- Why it is the way it is: the records in [`docs/adrs/`](docs/adrs/).
- Report a security problem: [SECURITY.md](SECURITY.md).
- Licence: [Apache-2.0](LICENSE). clerical began as a module of
  [herdr-voice](https://github.com/dafrick/herdr-voice).
