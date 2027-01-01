# The clerical package (ADR 0010): built from this repo's source with the caller's nixpkgs.
{
  lib,
  stdenv,
  rustPlatform,
}:
rustPlatform.buildRustPackage {
  pname = "clerical";
  version = (lib.importTOML ../Cargo.toml).package.version;

  # Only what the build and the tests read, so a change to the docs or scripts does not rebuild it.
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../clerical.toml
      ../src
      ../tests
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;

  # The tests start the fixture CLI, a script whose interpreter line the sandbox lacks. They need Linux's /proc.
  postPatch = "patchShebangs tests/fixtures";
  doCheck = stdenv.hostPlatform.isLinux;

  meta = {
    description = "Checks that a command-line tool behaves well for people and agents";
    homepage = "https://github.com/dafrick/clerical";
    license = lib.licenses.asl20;
    mainProgram = "clerical";
    platforms = lib.platforms.unix;
  };
}
