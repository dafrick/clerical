// `just release-check` and `just release-publish` (ADR 0010). A release is a tag `vX.Y.Z` on main; consumers pin that
// tag as a flake input, so there are no binaries to build here. The check keeps Cargo.toml and CHANGELOG.md in step;
// publishing creates the GitHub release for the tag, whose text is the version's section of CHANGELOG.md.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { report, repoRoot } from "./lib/repo.ts";
import type { Problem } from "./lib/repo.ts";
import { run } from "./lib/tools.ts";

/** `[package] version` of a Cargo.toml. */
export function cargoVersion(text: string): string {
  const pkg = text.split(/^(?=\[)/m).find((s) => s.startsWith("[package]")) ?? "";
  return /^version\s*=\s*"([^"]+)"/m.exec(pkg)?.[1] ?? "";
}

/** The text under `## <name>` in a change log, up to the next `## `; null when there is no such section. */
export function section(text: string, name: string): string | null {
  const part = text.split(/^## /m).slice(1).find((s) => s.split("\n")[0].trim() === name);
  return part === undefined ? null : part.slice(part.indexOf("\n") + 1).trim();
}

/** What keeps the tree from being released as its Cargo.toml version, or as `tag` when one is given. */
export function releaseProblems(cargo: string, changelog: string, tag?: string): Problem[] {
  const version = cargoVersion(cargo);
  const problems: Problem[] = [];
  const add = (file: string, rule: string, message: string) => problems.push({ file, rule, message });
  if (!/^\d+\.\d+\.\d+$/.test(version)) add("Cargo.toml", "release.version", `version "${version}" is not X.Y.Z`);
  if (!section(changelog, version)) add("CHANGELOG.md", "release.changelog", `has no section "## ${version}" with text in it`);
  if (tag !== undefined) {
    if (tag !== `v${version}`) add("Cargo.toml", "release.tag", `version is ${version}, but the tag is ${tag}`);
    if (section(changelog, "Unreleased")) {
      add("CHANGELOG.md", "release.unreleased", `move what is under "## Unreleased" into "## ${version}"`);
    }
  }
  return problems;
}

/** The problems of the tree at `root`, for `tag` when one is given. */
export function checkRelease(root: string, tag?: string): Problem[] {
  return releaseProblems(readFileSync(join(root, "Cargo.toml"), "utf8"), readFileSync(join(root, "CHANGELOG.md"), "utf8"), tag);
}

function publish(root: string, args: string[]): void {
  const really = args.includes("--publish");
  const version = cargoVersion(readFileSync(join(root, "Cargo.toml"), "utf8"));
  // In the release workflow the tag that started it; by hand, the tag this version would get.
  const tag = process.env.GITHUB_REF_NAME ?? `v${version}`;
  if (!report("release-publish", checkRelease(root, tag))) return;
  const notes = section(readFileSync(join(root, "CHANGELOG.md"), "utf8"), version) ?? "";
  const command = ["release", "create", tag, "--verify-tag", "--title", `clerical ${version}`, "--notes", notes];
  if (!really) {
    console.log(`dry run, nothing published; with --publish: gh release create ${tag}, with these notes:\n\n${notes}`);
    return;
  }
  const r = run("gh", command, { cwd: root });
  console.log(r.output.trim());
  if (r.status !== 0) process.exitCode = 1;
}

if (import.meta.main) {
  const [command, ...args] = process.argv.slice(2);
  if (command === "check" && args.length === 0) report("release-check", checkRelease(repoRoot));
  else if (command === "publish" && args.every((a) => a === "--publish")) publish(repoRoot, args);
  else {
    console.error("usage: node scripts/release.ts check | publish [--publish]");
    process.exitCode = 2;
  }
}
