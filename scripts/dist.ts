// `just dist-build` and `just dist-verify` (ADR 0010): what a release puts on npm and PyPI, in `dist/`.
//
// One static binary per platform, cross-compiled here with zig as the linker, so one machine builds them all. npm gets
// one package with every binary and a small launcher that picks one; PyPI gets one wheel per platform. A wheel is a zip
// file with a few metadata files, so no Python build tool is needed.
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { cargoVersion } from "./release.ts";
import { repoRoot } from "./lib/repo.ts";
import { run } from "./lib/tools.ts";

const repo = "https://github.com/dafrick/clerical";
const summary = "Checks a command-line tool against clig.dev and the AXI principles";

/** A platform we ship a binary for: Rust's name, Node's (`process.platform`-`process.arch`) and the wheel's tag. */
export interface Platform {
  target: string;
  node: string;
  wheel: string;
}

/** zig builds for macOS 15 by default; the build fails when that is no longer what the wheels say. */
const macOs = "15.0";

/** A static musl binary runs on every Linux, so its wheel carries the tags of both glibc and musl systems. */
export const platforms: Platform[] = [
  { target: "x86_64-unknown-linux-musl", node: "linux-x64", wheel: "manylinux_2_17_x86_64.manylinux2014_x86_64.musllinux_1_1_x86_64" },
  { target: "aarch64-unknown-linux-musl", node: "linux-arm64", wheel: "manylinux_2_17_aarch64.manylinux2014_aarch64.musllinux_1_1_aarch64" },
  { target: "x86_64-apple-darwin", node: "darwin-x64", wheel: "macosx_15_0_x86_64" },
  { target: "aarch64-apple-darwin", node: "darwin-arm64", wheel: "macosx_15_0_arm64" },
];

/** The README for a registry that does not know the repo: its relative links point at the tag on GitHub. */
export function absoluteLinks(readme: string, version: string): string {
  return readme.replace(/\]\((?!https?:|#|mailto:)([^)]+)\)/g, `](${repo}/blob/v${version}/$1)`);
}

/** The same package under two names, as npm refuses plain `clerical` (ADR 0011). */
export const npmNames = ["@dafrick/clerical", "clerical-check"];

/** The file `npm pack` writes for a package. */
export function tarball(name: string, version: string): string {
  return `${name.replace("@", "").replace("/", "-")}-${version}.tgz`;
}

export function npmManifest(name: string, version: string): object {
  return {
    name,
    version,
    description: summary,
    license: "Apache-2.0",
    // npm's trusted publishing compares this with the repository the workflow runs in.
    repository: { type: "git", url: `git+${repo}.git` },
    keywords: ["cli", "lint", "agents"],
    bin: { clerical: "launch.js" },
    os: [...new Set(platforms.map((p) => p.node.split("-")[0]))],
    cpu: [...new Set(platforms.map((p) => p.node.split("-")[1]))],
    engines: { node: ">=18" },
    // npm makes a new package under a scope private unless told otherwise.
    publishConfig: { access: "public" },
  };
}

/** Starts the binary for this machine in the same terminal and ends as it ended. Plain CommonJS, for old Nodes. */
export const launcher = `#!/usr/bin/env node
"use strict";
const { spawn } = require("node:child_process");
const { constants } = require("node:os");
const { join } = require("node:path");

const child = spawn(join(__dirname, "bin", process.platform + "-" + process.arch, "clerical"), process.argv.slice(2), { stdio: "inherit" });
// Passed on, and waited for. After Ctrl-C clerical gets the signal from the terminal as well, which does no harm.
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(signal, () => child.kill(signal));
child.on("error", (e) => {
  console.error("clerical: cannot start the binary for " + process.platform + "-" + process.arch + ": " + e.message);
  process.exit(1);
});
child.on("exit", (code, signal) => process.exit(code ?? 128 + constants.signals[signal]));
`;

/** The metadata files of a wheel, by path; RECORD lists every file of the wheel with its hash. */
export function wheelFiles(version: string, platform: Platform, readme: string, license: string, binary: Buffer): Map<string, string | Buffer> {
  const info = `clerical-${version}.dist-info`;
  const files = new Map<string, string | Buffer>([
    [`clerical-${version}.data/scripts/clerical`, binary],
    [`${info}/licenses/LICENSE`, license],
    [
      `${info}/METADATA`,
      [
        "Metadata-Version: 2.4",
        "Name: clerical",
        `Version: ${version}`,
        `Summary: ${summary}`,
        "License-Expression: Apache-2.0",
        "License-File: LICENSE",
        "Keywords: cli,lint,agents",
        `Project-URL: Repository, ${repo}`,
        `Project-URL: Changelog, ${repo}/blob/v${version}/CHANGELOG.md`,
        "Requires-Python: >=3.8",
        "Description-Content-Type: text/markdown",
        "",
        absoluteLinks(readme, version),
      ].join("\n"),
    ],
    [
      `${info}/WHEEL`,
      ["Wheel-Version: 1.0", "Generator: clerical-dist", "Root-Is-Purelib: false", ...platform.wheel.split(".").map((t) => `Tag: py3-none-${t}`), ""].join("\n"),
    ],
  ]);
  const record = [...files].map(([path, data]) => `${path},sha256=${createHash("sha256").update(data).digest("base64url")},${Buffer.byteLength(data)}`);
  files.set(`${info}/RECORD`, [...record, `${info}/RECORD,,`, ""].join("\n"));
  return files;
}

/** Runs a program and throws with its output when it fails. */
function must(cmd: string, args: string[], cwd: string, env: Record<string, string> = {}): string {
  const r = run(cmd, args, { cwd, env });
  if (r.status !== 0) throw new Error(`${cmd} ${args.join(" ")} failed (${r.status}):\n${r.output}`);
  return r.stdout;
}

/** The oldest macOS a Mach-O binary runs on, from its build-version load command; null when it has none. */
export function oldestMacOs(binary: Buffer): string | null {
  const buildVersion = 0x32;
  let at = 32;
  for (let left = binary.readUInt32LE(16); left > 0; left--) {
    if (binary.readUInt32LE(at) === buildVersion) {
      const v = binary.readUInt32LE(at + 12);
      return `${v >>> 16}.${(v >>> 8) & 0xff}`;
    }
    at += binary.readUInt32LE(at + 4);
  }
  return null;
}

/**
 * Packs `files` into the wheel `out`. The same files give the same bytes, whenever it runs: PyPI refuses a file it has
 * under the same name with another hash, so a release that stopped halfway could not be finished otherwise.
 */
export function packWheel(files: Map<string, string | Buffer>, stage: string, out: string): void {
  const time = new Date("2020-01-01T00:00:00Z");
  for (const [path, data] of files) {
    mkdirSync(join(stage, path, ".."), { recursive: true });
    writeFileSync(join(stage, path), data);
    chmodSync(join(stage, path), path.includes(".data/scripts/") ? 0o755 : 0o644);
    utimesSync(join(stage, path), time, time);
  }
  // -X: no user IDs or extra times; -D: no folders. The order is that of `files`, the metadata last, as the format asks.
  must("zip", ["-q", "-X", "-D", out, ...files.keys()], stage, { TZ: "UTC" });
}

function build(root: string): void {
  const version = cargoVersion(readFileSync(join(root, "Cargo.toml"), "utf8"));
  const [readme, license] = ["README.md", "LICENSE"].map((f) => readFileSync(join(root, f), "utf8"));
  must("cargo", ["zigbuild", "--release", "--locked", ...platforms.flatMap((p) => ["--target", p.target])], root, {
    CARGO_PROFILE_RELEASE_STRIP: "true",
  });
  const binary = (p: Platform) => join(root, "target", p.target, "release", "clerical");

  const dist = join(root, "dist");
  rmSync(dist, { recursive: true, force: true });
  const stage = mkdtempSync(join(tmpdir(), "clerical-dist-"));
  try {
    const npm = join(stage, "npm");
    mkdirSync(npm);
    writeFileSync(join(npm, "launch.js"), launcher, { mode: 0o755 });
    writeFileSync(join(npm, "README.md"), absoluteLinks(readme, version));
    writeFileSync(join(npm, "LICENSE"), license);
    for (const p of platforms) {
      mkdirSync(join(npm, "bin", p.node), { recursive: true });
      copyFileSync(binary(p), join(npm, "bin", p.node, "clerical"));
      chmodSync(join(npm, "bin", p.node, "clerical"), 0o755);
    }
    mkdirSync(join(dist, "npm"), { recursive: true });
    for (const name of npmNames) {
      writeFileSync(join(npm, "package.json"), `${JSON.stringify(npmManifest(name, version), null, 2)}\n`);
      must("npm", ["pack", "--pack-destination", join(dist, "npm")], npm);
    }

    mkdirSync(join(dist, "pypi"));
    for (const p of platforms) {
      const data = readFileSync(binary(p));
      const oldest = p.node.startsWith("darwin") ? oldestMacOs(data) : macOs;
      if (oldest !== macOs) throw new Error(`${p.target} needs macOS ${oldest}, but its wheel and the README say ${macOs}`);
      packWheel(wheelFiles(version, p, readme, license, data), join(stage, p.target), join(dist, "pypi", `clerical-${version}-py3-none-${p.wheel}.whl`));
    }
  } finally {
    rmSync(stage, { recursive: true, force: true });
  }
  for (const dir of ["npm", "pypi"]) for (const f of readdirSync(join(dist, dir))) console.log(relative(root, join(dist, dir, f)));
}

/** Installs each package the way a person does and lets the installed clerical check itself. */
function check(root: string): void {
  const version = cargoVersion(readFileSync(join(root, "Cargo.toml"), "utf8"));
  const dir = mkdtempSync(join(tmpdir(), "clerical-installed-"));
  try {
    const installed = npmNames.map((name, i) => {
      const prefix = join(dir, `npm-${i}`);
      const file = join(root, "dist", "npm", tarball(name, version));
      must("npm", ["install", "--silent", "--offline", "--ignore-scripts", "--cache", join(dir, "cache"), "--prefix", prefix, file], dir);
      return [`npm ${name}`, join(prefix, "node_modules", ".bin", "clerical")];
    });
    must("uv", ["venv", "--quiet", "--no-python-downloads", join(dir, "venv")], dir);
    const wheels = join(root, "dist", "pypi");
    const uv = { VIRTUAL_ENV: join(dir, "venv"), UV_CACHE_DIR: join(dir, "uv") };
    must("uv", ["pip", "install", "--quiet", "--no-index", "--find-links", wheels, `clerical==${version}`], dir, uv);
    for (const [from, bin] of [...installed, ["PyPI", join(dir, "venv", "bin", "clerical")]]) {
      const printed = must(bin, ["--version"], dir).trim();
      if (printed !== `clerical ${version}`) throw new Error(`the ${from} package prints "${printed}"`);
      // proc.no-leftover reads /proc.
      let config = readFileSync(join(root, "clerical.toml"), "utf8");
      if (process.platform !== "linux") config += '\n[off]\n"proc.no-leftover" = "needs Linux"\n';
      writeFileSync(join(dir, "clerical.toml"), config);
      must(bin, ["check", "--config", join(dir, "clerical.toml"), "--", bin], dir);
      console.log(`${from} package: installs and passes its own checks on ${process.platform}-${process.arch}`);
    }
    must("cargo", ["package", "--locked", "--allow-dirty", "--quiet"], root);
    console.log("crate: packs and builds from the packed files");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

if (import.meta.main) {
  const command = process.argv[2];
  if (command === "build") build(repoRoot);
  else if (command === "check") check(repoRoot);
  else {
    console.error("usage: node scripts/dist.ts build | check");
    process.exitCode = 2;
  }
}
