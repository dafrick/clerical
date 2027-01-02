## Context

ADR 0010 decides where clerical is published. This is how.

## Decisions

1. **One machine builds every binary**, with zig as the linker. clerical has no C code, so nothing else is needed. The
   Linux binaries are static (musl) and run on any Linux, so their wheels carry both the glibc and the musl tags.
2. **One npm package with all four binaries** (3 MB packed) and a launcher, not one package per platform: one name to
   own and one publisher to set up. The cost is a larger download.
3. **The wheels are written by our script.** maturin would tag a musl binary for musl systems only, and mean two more
   builds.
4. **Tokens.** The job proves its identity to each registry and gets a token for minutes; none is stored. uv and npm do
   this themselves; for crates.io the script does what its GitHub action does, so workflows still only run recipes.
5. **Order:** crates.io, PyPI, npm, GitHub. Each is skipped when it has the version, so a rerun finishes a release, and
   the first versions published by hand are skipped too.
6. **First release, by the owner:** `cargo publish` at the tag v0.1.0. npm refused the name `clerical`, so the rest
   starts at 0.1.1 under the names of ADR 0011: `npm publish` of both files by hand, `clerical-check` first,
   then the tag, then the approval.
   PyPI has a pending publisher, which needs no first version. crates.io's publisher can be set right away. npm drops
   one that is not used within two days, and the workflow skips npm for 0.1.1, so npm's are set right before the next
   release.

## Risks / Trade-offs

- The macOS binaries need macOS 15, which is what zig builds for; the build fails when the wheels say something else.
- The Intel macOS binary is built but run by no CI machine.
- The publishing itself can only be tried for real. A refusal stops it and a rerun continues.
