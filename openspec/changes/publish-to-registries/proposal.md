## Why

Most projects that could use clerical have no Nix. The owner wants it on crates.io, npm and PyPI from the first release
(ADR 0010).

## What Changes

- A release also goes to crates.io, npm and PyPI, as `clerical`, and on npm as `@dafrick/clerical` and
  `clerical-check` (ADR 0011).
- npm and PyPI carry static binaries for Linux and macOS, on x86-64 and ARM.
- CI installs and runs the packages on Linux x86-64, Linux ARM and macOS ARM.
- The README presents clerical as a checker for clig.dev and AXI, and says what it covers of each.

Out of scope: Windows, Homebrew, and source packages on PyPI.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `releases`: where a release goes, and how a stopped one is finished.

## Impact

The dev shell gains cargo-zigbuild, zig, zip, uv and Python. No rule changes.
