# The one development environment (ADR 0006). CI runs `nix develop -c just <recipe>` in it.
{
  mkShell,
  rustToolchain,
  nodejs_24,
  pnpm,
  just,
  cargo-deny,
  cargo-zigbuild,
  zig,
  zip,
  uv,
  python3,
  gitleaks,
  zizmor,
  lefthook,
  openspec,
  git,
  gh,
}:
mkShell {
  name = "clerical";
  packages = [
    rustToolchain
    # Runs the repo scripts (scripts/); pnpm installs their type checker.
    nodejs_24
    pnpm
    just
    cargo-deny
    gitleaks
    zizmor
    lefthook
    openspec
    # Build, try out and publish the packages for npm and PyPI (scripts/dist.ts, scripts/release.ts).
    cargo-zigbuild
    zig
    zip
    uv
    python3
    git
    # Creates the GitHub release (scripts/release.ts).
    gh
  ];
  env.DO_NOT_TRACK = "1";
}
