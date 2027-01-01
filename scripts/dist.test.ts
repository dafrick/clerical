import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { absoluteLinks, launcher, npmManifest, platforms, wheelFiles } from "./dist.ts";

test("relative links point at the tag; others stay", () => {
  assert.equal(
    absoluteLinks("[a](docs/x.md#y) [b](#here) [c](https://x.org)", "1.2.3"),
    "[a](https://github.com/dafrick/clerical/blob/v1.2.3/docs/x.md#y) [b](#here) [c](https://x.org)",
  );
});

test("the npm package is limited to the platforms it has a binary for", () => {
  const m = npmManifest("1.2.3") as { os: string[]; cpu: string[]; scripts?: unknown };
  const allowed = m.os.flatMap((os) => m.cpu.map((cpu) => `${os}-${cpu}`)).sort();
  assert.deepEqual(allowed, platforms.map((p) => p.node).sort());
  assert.equal(m.scripts, undefined);
});

test("a wheel's RECORD lists every file with its hash, and WHEEL every tag", () => {
  const files = wheelFiles("1.2.3", platforms[0], "# r", "licence", Buffer.from("bin"));
  const record = String(files.get("clerical-1.2.3.dist-info/RECORD")).trim().split("\n");
  assert.equal(record.length, files.size);
  const hash = createHash("sha256").update("bin").digest("base64url");
  assert.equal(record[0], `clerical-1.2.3.data/scripts/clerical,sha256=${hash},3`);
  assert.equal(String(files.get("clerical-1.2.3.dist-info/WHEEL")).match(/^Tag: /gm)?.length, 3);
});

/** Runs the launcher with a fake binary for this machine, or none. */
function launch(script: string | null, ...args: string[]) {
  const dir = mkdtempSync(join(tmpdir(), "launch-"));
  try {
    writeFileSync(join(dir, "launch.js"), launcher);
    const bin = join(dir, "bin", `${process.platform}-${process.arch}`);
    mkdirSync(bin, { recursive: true });
    if (script !== null) {
      writeFileSync(join(bin, "clerical"), `#!/bin/sh\n${script}\n`);
      chmodSync(join(bin, "clerical"), 0o755);
    }
    return spawnSync("node", [join(dir, "launch.js"), ...args], { encoding: "utf8" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("the launcher passes the arguments, the output and the exit code on", () => {
  const r = launch('echo "$#:$2"; exit 2', "a", "b c");
  assert.equal(r.stdout, "2:b c\n");
  assert.equal(r.status, 2);
});

test("the launcher ends with 128 plus the signal that ended clerical", () => {
  assert.equal(launch("kill -KILL $$").status, 137);
});

test("the launcher says so when it has no binary for the machine", () => {
  const r = launch(null);
  assert.equal(r.status, 1);
  assert.match(r.stderr, /cannot start the binary for/);
});
