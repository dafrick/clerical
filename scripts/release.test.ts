import { test } from "node:test";
import assert from "node:assert/strict";
import { cargoVersion, releaseProblems, section } from "./release.ts";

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
