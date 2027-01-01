import { test } from "node:test";
import assert from "node:assert/strict";
import { cargoVersion, publishAll, releaseProblems, section } from "./release.ts";
import type { Destination } from "./release.ts";

const cargo = '[package]\nname = "clerical"\nversion = "0.2.0"\n\n[dependencies]\nx = "1"\n';
const log = "# Changelog\n\n## Unreleased\n\n## 0.2.0\n\nNew rule.\n\n## 0.1.0\n\nFirst.\n";
const rules = (c: string, l: string, tag?: string) => releaseProblems(c, l, tag).map((p) => p.rule);

test("reads the package's version, not a dependency's", () => {
  assert.equal(cargoVersion(cargo), "0.2.0");
  assert.equal(cargoVersion('[dependencies]\nversion = "9.9.9"\n'), "");
});

test("a section ends at the next one", () => {
  assert.equal(section(log, "0.2.0"), "New rule.");
  assert.equal(section(log, "0.1.0"), "First.");
  assert.equal(section(log, "0.3.0"), null);
});

test("passes when the version has its section and the tag matches", () => {
  assert.deepEqual(rules(cargo, log), []);
  assert.deepEqual(rules(cargo, log, "v0.2.0"), []);
});

test("fails on a version without a section, or with an empty one", () => {
  assert.deepEqual(rules(cargo.replace("0.2.0", "0.3.0"), log), ["release.changelog"]);
  assert.deepEqual(rules(cargo, "# Changelog\n\n## 0.2.0\n\n## 0.1.0\n\nFirst.\n"), ["release.changelog"]);
});

test("fails on a version that is not X.Y.Z", () => {
  assert.deepEqual(rules(cargo.replace("0.2.0", "0.2"), "## 0.2\n\nx\n"), ["release.version"]);
});

test("a tag must be the version's, with nothing left under Unreleased", () => {
  assert.deepEqual(rules(cargo, log, "v0.1.0"), ["release.tag"]);
  const open = log.replace("## Unreleased\n", "## Unreleased\n\nMore.\n");
  assert.deepEqual(rules(cargo, open), []);
  assert.deepEqual(rules(cargo, open, "v0.2.0"), ["release.unreleased"]);
});

/** Destinations that record what is published; `has` are there already, `fails` refuses. */
function places(has: string[], fails?: string) {
  const done: string[] = [];
  const list: Destination[] = ["a", "b", "c"].map((name) => ({
    name,
    published: async () => has.includes(name),
    publish: async () => {
      if (name === fails) throw new Error(`${name} refused`);
      done.push(name);
    },
  }));
  return { done, list };
}

test("publishes only where the version is missing, so a rerun finishes a release", async () => {
  const { done, list } = places(["a"]);
  await publishAll(list, true, () => {});
  assert.deepEqual(done, ["b", "c"]);
});

test("a dry run publishes nothing and says what it would do", async () => {
  const { done, list } = places(["a"]);
  const lines: string[] = [];
  await publishAll(list, false, (l) => lines.push(l));
  assert.deepEqual(done, []);
  assert.deepEqual(lines, ["a: already published, skipped", "b: would publish", "c: would publish"]);
});

test("stops at the first refusal", async () => {
  const { done, list } = places([], "b");
  await assert.rejects(publishAll(list, true, () => {}), /b refused/);
  assert.deepEqual(done, ["a"]);
});
