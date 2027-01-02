# 0011. Publish to npm as @dafrick/clerical and clerical-check

- Status: Accepted
- Date: 2027-01-02
- Authors: @dafrick
- Scope: `scripts/dist.ts`, `scripts/release.ts`, `README.md`
- Change: publish-to-registries
- Supersedes: none
- Overrides: [0010](0010-release-tagged-versions.md)
- Enforced by: review

## Summary

In the context of publishing clerical on npm, facing npm's refusal of the name `clerical`, we decided to publish the same
package as `@dafrick/clerical` and as `clerical-check`, and not only one of them, to achieve a name that is certainly
ours and one that is short to type, accepting two packages to publish and look after.

## Context

npm refuses a new name that is close to an existing one; `clerical` is too close to `lexical`. It says so only when the
package is published. Names under an account's own scope are not compared. crates.io took `clerical`.

## Options considered

1. **Only `@dafrick/clerical`**: cannot be refused or taken, but is tied to one account and longer to type.
2. **Only `clerical-check`**: short, but npm may refuse it.
3. **Both**: each has its use, at the cost of a second package with its own publisher.
4. **Ask npm for `clerical`**: no certain answer, and the release would wait for it.

## Decision

- ADR 0010 names the npm package `clerical`. Instead, each release MUST be on npm as `@dafrick/clerical` and as
  `clerical-check`, with the same files and version. The last rule below also replaces its
  "by hand from the tag", for npm. The rest of ADR 0010 holds.
- Both MUST install the command `clerical`. The docs MUST lead with `@dafrick/clerical`.
- The first version under a new npm name MUST be published by hand from the commit on `main` that gets the tag, before it
  is tagged, the name npm may refuse first, so that a refusal does not cost a version.

## Consequences

- `npx clerical` works only in a project that has one of the packages installed.
- Each package needs its own trusted publisher, and a release can stop between them; a rerun finishes it.

## Links

- npm's rule on similar names: https://docs.npmjs.com/package-name-guidelines
- ADR 0010 (how clerical is released).
