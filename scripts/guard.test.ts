import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { inEnvironment, processesWhere, stopAll } from "./lib/leftovers.ts";

const script = join(import.meta.dirname, "guard.ts");
const linux = { skip: process.platform !== "linux" && "Linux only" };

/** Runs `sh -c <command>` under the guard, with a tag in the environment the run's processes inherit. */
function guarded(command: string, tag: string) {
  return spawnSync("node", [script, "sh", "-c", command], { encoding: "utf8", env: { ...process.env, GUARD_TAG: tag } });
}

/** The running processes with this tag. */
const tagged = (tag: string) => processesWhere((environ) => environ.split("\0").includes(`GUARD_TAG=${tag}`));

test("an environment names a folder by a variable whose value is the folder, a path in it or a list that has one", () => {
  const env = (...vars: string[]) => `${vars.join("\0")}\0`;
  assert.ok(inEnvironment(env("TMPDIR=/tmp/run-ab"), "/tmp/run-ab"));
  assert.ok(inEnvironment(env("A=1", "XDG_RUNTIME_DIR=/tmp/run-ab/x/run"), "/tmp/run-ab"));
  assert.ok(inEnvironment(env("PATH=/bin:/tmp/run-ab/bin"), "/tmp/run-ab"));
  assert.equal(inEnvironment(env("TMPDIR=/tmp/run-abc"), "/tmp/run-ab"), false);
  assert.equal(inEnvironment(env("NOTE=see /tmp/run-ab"), "/tmp/run-ab"), false);
});

test("passes the command's status through when it leaves nothing", linux, () => {
  const r = guarded('test -d "$TMPDIR" && exit 3', `clean-${process.pid}`);
  assert.equal(r.status, 3, r.stderr);
  assert.equal(r.stderr, "");
});

test("fails a run that leaves a process behind, names it and stops it, and leaves other processes alone", linux, () => {
  const tag = `left-${process.pid}`;
  const theirs = spawn("sleep", ["infinity"], { env: { ...process.env, GUARD_TAG: tag }, stdio: "ignore" });
  try {
    const r = guarded("setsid sleep infinity </dev/null >/dev/null 2>&1 &", tag);
    assert.equal(r.status, 1, r.stderr);
    assert.match(r.stderr, /leftover process \d+: .*sleep infinity/);
    assert.deepEqual(tagged(tag).map((p) => p.pid), [theirs.pid]);
  } finally {
    theirs.kill();
  }
});

test("keeps a failing command's status when it also leaves a process or a file", linux, () => {
  const r = guarded(': > "$TMPDIR/left"; setsid sleep infinity </dev/null >/dev/null 2>&1 & exit 4', `failed-${process.pid}`);
  assert.equal(r.status, 4, r.stderr);
  assert.match(r.stderr, /leftover process/);
});

test("fails a run that leaves files in its TMPDIR, names them and removes the folder", linux, () => {
  const r = guarded('echo "$TMPDIR"; mkdir "$TMPDIR/a" && : > "$TMPDIR/b"', `files-${process.pid}`);
  assert.equal(r.status, 1, r.stderr);
  assert.match(r.stderr, /^leftover in TMPDIR: a\/$/m);
  assert.match(r.stderr, /^leftover in TMPDIR: b$/m);
  assert.equal(existsSync(r.stdout.trim()), false);
});

test("stopAll leaves a reused pid alone: one whose start time differs from when it was found", linux, async () => {
  const other = spawn("sleep", ["infinity"], { stdio: "ignore" });
  try {
    await new Promise((r) => other.once("spawn", r));
    let rounds = 0;
    const left = await stopAll(() => (rounds++ < 2 ? [{ pid: other.pid!, command: "sleep infinity", start: "1" }] : []), 0);
    assert.deepEqual(left, []);
    assert.equal(other.signalCode, null);
  } finally {
    other.kill("SIGKILL");
  }
});
