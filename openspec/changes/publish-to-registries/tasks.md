## 1. Packages

- [x] 1.1 Build the binaries, the npm package and the wheels; verify `just dist-verify` installs and runs them
- [x] 1.2 Run it in CI on Linux x86-64, Linux ARM and macOS; verify the jobs pass
- [x] 1.3 Publish to each registry in the release workflow; verify with tests that a rerun skips what is there

## 2. README

- [x] 2.1 Say what clerical covers of clig.dev and AXI; verify `docs-check` fails when a rule is not named
- [x] 2.2 The owner reviews the README

## 3. First release

- [x] 3.1 The owner publishes 0.1.0 to crates.io by hand, and sets the publishers on crates.io and PyPI
- [ ] 3.2 The owner publishes 0.1.1 to npm by hand, under both names
- [ ] 3.3 The workflow publishes the rest; verify `npx`, `uvx` and `cargo install` each run 0.1.1
- [ ] 3.4 The owner sets npm's publishers right before the next release
- [ ] 3.5 Archive this change
