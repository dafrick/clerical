// `just docs-check`: the repo has its documents, CLAUDE.md is only the pointer, AGENTS.md points to README,
// CONTRIBUTING, the ADRs and OpenSpec, links in them resolve, the README names every rule, and .github/CODEOWNERS has no default owner (ADR 0003).
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { brokenLinks, isLocalLink, markdownLinks, report, repoRelative, repoRoot } from "../lib/repo.ts";
import type { Problem } from "../lib/repo.ts";

const docs = ["README.md", "CONTRIBUTING.md", "AGENTS.md", "CLAUDE.md"];
const codeownersPath = ".github/CODEOWNERS";
/** Patterns that match every file in the repo. */
const catchAll = new Set(["*", "**", "/", "/*", "/**", "**/*", "/**/*"]);
const linkedDocs = ["README.md", "CONTRIBUTING.md", "AGENTS.md", "SECURITY.md", "CHANGELOG.md"];

function checkDocuments(root: string): Problem[] {
  const problems: Problem[] = [];
  for (const name of docs) {
    if (!existsSync(join(root, name))) {
      problems.push({ file: name, rule: "docs.missing-file", message: `${name} is missing` });
    }
  }
  const claude = "CLAUDE.md";
  if (existsSync(join(root, claude)) && readFileSync(join(root, claude), "utf8").trim() !== "@AGENTS.md") {
    problems.push({ file: claude, rule: "docs.claude-pointer", message: "CLAUDE.md must hold only `@AGENTS.md`" });
  }
  const agents = "AGENTS.md";
  if (existsSync(join(root, agents))) {
    // Link targets as repo paths, so `./README.md` and `README.md` are the same.
    const targets = markdownLinks(readFileSync(join(root, agents), "utf8"))
      .filter((l) => isLocalLink(l.target))
      .map((l) => repoRelative(root, root, l.target.split("#")[0]))
      .filter((p): p is string => p !== null)
      .map((p) => p.replace(/\/$/, ""));
    const required = ["README.md", "CONTRIBUTING.md", "docs/adrs", "openspec"];
    const missing = required.filter((r) => !targets.some((p) => p === r || p.startsWith(`${r}/`)));
    if (missing.length > 0) {
      problems.push({
        file: agents,
        rule: "docs.agents-pointers",
        message: `AGENTS.md must link to README.md, CONTRIBUTING.md, docs/adrs/ and openspec/; missing: ${missing
          .map((m) => (m.startsWith("docs/adrs") || m === "openspec" ? `${m}/` : m.split("/").pop()))
          .join(", ")}`,
      });
    }
  }
  for (const name of linkedDocs) {
    if (!existsSync(join(root, name))) continue;
    for (const link of brokenLinks(root, name)) {
      problems.push({ file: name, line: link.line, rule: "docs.broken-link", message: `link to ${link.target} ${link.reason}` });
    }
  }
  return problems;
}

/** The README's tables say what clerical covers, so they name every rule in src/rules/. */
function checkRules(root: string): Problem[] {
  const dir = join(root, "src", "rules");
  if (!existsSync(dir)) return [];
  const readme = existsSync(join(root, "README.md")) ? readFileSync(join(root, "README.md"), "utf8") : "";
  return readdirSync(dir)
    .filter((f) => f.endsWith(".rs"))
    .flatMap((f) => [...readFileSync(join(dir, f), "utf8").matchAll(/^ {4}id: "([a-z.-]+)",$/gm)].map((m) => m[1]))
    .filter((id) => !readme.includes(`\`${id}\``))
    .map((id) => ({ file: "README.md", rule: "docs.rule-missing", message: `"What it checks" does not name the rule ${id}` }));
}

/** Only the owner's paths have a code owner (ADR 0003): no default owner. */
function checkCodeowners(root: string): Problem[] {
  const problems: Problem[] = [];
  const file = join(root, codeownersPath);
  if (!existsSync(file)) {
    return [{ file: codeownersPath, rule: "docs.missing-file", message: `${codeownersPath} is missing` }];
  }
  const current = readFileSync(file, "utf8");
  if (current.includes("\r")) {
    return [{ file: codeownersPath, rule: "docs.line-endings", message: "uses CRLF line endings; save it with LF" }];
  }
  current.split("\n").forEach((raw, i) => {
    const [pattern, ...owners] = raw.trim().split(/\s+/);
    if (catchAll.has(pattern) && owners.length > 0 && !owners[0].startsWith("#")) {
      problems.push({
        file: codeownersPath,
        line: i + 1,
        rule: "docs.codeowners-default",
        message: `\`${pattern}\` gives every file a code owner; list only the paths the owner approves (ADR 0003)`,
      });
    }
  });
  return problems;
}

/** Every problem with the repo's documents under `root`. */
export function checkDocs(root: string): Problem[] {
  return [...checkDocuments(root), ...checkRules(root), ...checkCodeowners(root)];
}

if (import.meta.main) report("docs-check", checkDocs(repoRoot));
