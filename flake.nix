{
  description = "clerical: checks a command-line tool against clig.dev and the AXI principles";

  inputs = {
    # Stable channel; Dependabot's `nix` ecosystem proposes newer inputs weekly.
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    # Only for the development shell. The package builds with nixpkgs' own Rust, so a consumer never fetches it.
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      lib = nixpkgs.lib;
      # Linux is the full environment. On macOS clerical builds, but `proc.no-leftover` needs /proc (README, Limits).
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      # What consumers use (ADR 0010): the package, or the overlay to build it with their own nixpkgs.
      packages = forAllSystems (pkgs: rec {
        clerical = pkgs.callPackage ./nix/package.nix { };
        default = clerical;
      });

      overlays.default = final: _prev: { clerical = final.callPackage ./nix/package.nix { }; };

      devShells = forAllSystems (pkgs: {
        default = pkgs.callPackage ./nix/shell.nix {
          # The one toolchain, from rust-toolchain.toml (also read by rustup on the manual path).
          rustToolchain =
            (pkgs.extend rust-overlay.overlays.default).rust-bin.fromRustupToolchainFile
              ./rust-toolchain.toml;
        };
      });

      # `nix flake check` builds the package, which runs clerical's tests in the sandbox, and the shell.
      checks = forAllSystems (pkgs: {
        package = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
        devShell = self.devShells.${pkgs.stdenv.hostPlatform.system}.default;
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
