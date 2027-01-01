import { test } from "node:test";
import assert from "node:assert/strict";
import { checkDocs } from "./docs.ts";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { makeTree, writeTree } from "../lib/fixture.ts";

const pointers = "- [README.md](README.md)\n- [CONTRIBUTING.md](CONTRIBUTING.md)\n";
const agents = `${pointers}- [ADRs](docs/adrs/)\n- [OpenSpec](openspec/)\n`;

/** A tree that passes: every document, and a CODEOWNERS for the owner's paths. */
function goodTree(): string {
  const root = makeTree({
    "README.md": "# Repo\n\nSee [contributing](CONTRIBUTING.md).\n",
    "CONTRIBUTING.md": "# Contributing\n",
    "AGENTS.md": agents,
    "CLAUDE.md": "@AGENTS.md\n",
    "docs/adrs/0000-x.md": "",
    "openspec/config.yaml": "",
    ".github/CODEOWNERS": "# Only what the owner approves.\n/.github/ @owner\n",
  });
  return root;
}

const rules = (root: string) => checkDocs(root).map((p) => `${p.file}: ${p.rule}`);

test("passes on a complete tree", () => {
  assert.deepEqual(checkDocs(goodTree()), []);
});

test("names a missing root document", () => {
  const root = goodTree();
  writeTree(root, { "CONTRIBUTING.md": null });
  assert.deepEqual(rules(root), ["CONTRIBUTING.md: docs.missing-file", "README.md: docs.broken-link", "AGENTS.md: docs.broken-link"]);
});

test("fails when CLAUDE.md holds more than the pointer", () => {
  const root = goodTree();
  writeTree(root, { "CLAUDE.md": "@AGENTS.md\n\nAlso do this.\n" });
  assert.deepEqual(rules(root), ["CLAUDE.md: docs.claude-pointer"]);
});

test("fails when AGENTS.md does not point to README and CONTRIBUTING", () => {
  const root = goodTree();
  writeTree(root, { "AGENTS.md": "- [README.md](README.md)\n" });
  assert.deepEqual(rules(root), ["AGENTS.md: docs.agents-pointers"]);
});

test("fails when AGENTS.md does not point to the ADRs and OpenSpec", () => {
  const root = goodTree();
  writeTree(root, { "AGENTS.md": pointers });
  const problems = checkDocs(root);
  assert.deepEqual(problems.map((p) => `${p.file}: ${p.rule}`), ["AGENTS.md: docs.agents-pointers"]);
  assert.match(problems[0].message, /docs\/adrs\/ and openspec\//);
});

test("AGENTS.md pointers may be written as ./ links", () => {
  const root = goodTree();
  writeTree(root, { "AGENTS.md": "- [r](./README.md)\n- [c](./CONTRIBUTING.md)\n- [a](./docs/adrs)\n- [o](openspec/config.yaml)\n" });
  assert.deepEqual(checkDocs(root), []);
});

test("a CRLF .github/CODEOWNERS gets one clear line-ending error", () => {
  const root = goodTree();
  const text = readFileSync(join(root, ".github/CODEOWNERS"), "utf8");
  writeTree(root, { ".github/CODEOWNERS": text.replace(/\n/g, "\r\n") });
  const problems = checkDocs(root);
  assert.deepEqual(problems.map((p) => p.rule), ["docs.line-endings"]);
});

test("fails on a default owner for every file in .github/CODEOWNERS", () => {
  for (const pattern of ["*", "**", "/", "/*", "/**", "**/*", "/**/*"]) {
    const root = goodTree();
    writeTree(root, { ".github/CODEOWNERS": `${pattern} @owner\n/.github/ @owner\n` });
    const problems = checkDocs(root);
    assert.deepEqual(problems.map((p) => `${p.file}:${p.line}: ${p.rule}`), [".github/CODEOWNERS:1: docs.codeowners-default"], pattern);
  }
});

test("a catch-all line without an owner is not a default owner", () => {
  const root = goodTree();
  writeTree(root, { ".github/CODEOWNERS": "*\n# * @owner\n/.github/ @owner\n" });
  assert.deepEqual(checkDocs(root), []);
});

test("fails on a missing .github/CODEOWNERS", () => {
  const root = goodTree();
  writeTree(root, { ".github/CODEOWNERS": null });
  assert.deepEqual(rules(root), [".github/CODEOWNERS: docs.missing-file"]);
});

test("names a broken link with its line", () => {
  const root = goodTree();
  writeTree(root, { "README.md": "# Example\n\nSee [gone](docs/gone.md).\n" });
  const problems = checkDocs(root);
  assert.deepEqual(problems.map((p) => `${p.file}:${p.line}: ${p.rule}`), [
    "README.md:3: docs.broken-link",
  ]);
});

test("fails on a rule the README does not name", () => {
  const root = goodTree();
  writeTree(root, { "src/rules/exit.rs": 'pub const A: Rule = Rule {\n    id: "exit.new-rule",\n};\n' });
  assert.deepEqual(rules(root), ["README.md: docs.rule-missing"]);
  writeTree(root, { "README.md": "`exit.new-rule`\n" });
  assert.deepEqual(rules(root), []);
});
