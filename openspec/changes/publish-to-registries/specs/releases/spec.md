## ADDED Requirements

### Requirement: Clerical installs with common package managers
Each release SHALL be on crates.io and PyPI as `clerical`, and on npm as `@dafrick/clerical` and `clerical-check`, at the release's version. Installing from npm or PyPI
SHALL need no compiler, run no install script and download nothing more.

#### Scenario: A Node project on a Mac
- **GIVEN** a Mac with Node and no Rust
- **WHEN** a person runs `npx @dafrick/clerical --version`
- **THEN** it prints the version

#### Scenario: An unsupported system
- **WHEN** a person installs clerical with pip on Windows
- **THEN** pip says there is no version for that system

### Requirement: A release can be finished
Publishing SHALL skip each place that has the version already, and SHALL stop at the first refusal.

#### Scenario: One registry was down
- **GIVEN** a release that reached crates.io and PyPI but not npm
- **WHEN** the workflow runs again
- **THEN** it publishes to npm and GitHub only

### Requirement: Only merged commits are released
Publishing SHALL refuse a tag whose commit is not on `main`, and SHALL run only in the release workflow.

#### Scenario: A tag on a branch
- **WHEN** a version tag is pushed on a commit that was never merged
- **THEN** nothing is published
