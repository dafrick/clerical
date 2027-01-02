// `just release-check` and `just release-publish` (ADR 0010). A release is a tag `vX.Y.Z` on main. The check
// keeps Cargo.toml and CHANGELOG.md in step; publishing puts the version on crates.io, PyPI and npm (from `dist/`, which
// scripts/dist.ts builds) and creates the GitHub release, whose text is the version's section of CHANGELOG.md.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { report, repoRoot } from "./lib/repo.ts";
import type { Problem } from "./lib/repo.ts";
import { run } from "./lib/tools.ts";
import { npmNames, tarball } from "./dist.ts";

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

/** One place a release goes: how to see whether it is there, and how to put it there. */
export interface Destination {
  name: string;
  published: () => Promise<boolean>;
  publish: () => Promise<void>;
}

/**
 * Publishes to each destination in turn, skipping the ones that have the version, so a release that stopped halfway is
 * finished by running it again. Stops at the first failure.
 */
export async function publishAll(destinations: Destination[], really: boolean, log: (line: string) => void): Promise<void> {
  for (const d of destinations) {
    if (await d.published()) log(`${d.name}: already published, skipped`);
    else if (!really) log(`${d.name}: would publish`);
    else {
      await d.publish();
      log(`${d.name}: published`);
    }
  }
}

/** Registries ask automated clients to name themselves. */
const headers = { "User-Agent": "clerical-release", "Content-Type": "application/json" };

/** Whether `url` exists; anything but a clear yes or no is an error, never a guess. */
async function exists(url: string): Promise<boolean> {
  const r = await fetch(url, { headers });
  if (r.status === 200) return true;
  if (r.status === 404) return false;
  throw new Error(`${url} answered ${r.status}`);
}

async function json(r: Response, what: string): Promise<Record<string, string>> {
  if (!r.ok) throw new Error(`${what} failed (${r.status}): ${await r.text()}`);
  return (await r.json()) as Record<string, string>;
}

/** Runs `use` with a short-lived crates.io token, got for this workflow's identity (trusted publishing), and ends it. */
async function withCratesToken(use: (token: string) => void): Promise<void> {
  const { ACTIONS_ID_TOKEN_REQUEST_URL: url, ACTIONS_ID_TOKEN_REQUEST_TOKEN: bearer } = process.env;
  if (!url || !bearer) throw new Error("not in a GitHub job with `id-token: write`, which trusted publishing needs");
  const id = await json(await fetch(`${url}&audience=crates.io`, { headers: { Authorization: `bearer ${bearer}` } }), "getting the job's identity");
  const tokens = "https://crates.io/api/v1/trusted_publishing/tokens";
  const { token } = await json(await fetch(tokens, { method: "POST", headers, body: JSON.stringify({ jwt: id.value }) }), "getting a crates.io token");
  try {
    use(token);
  } finally {
    await fetch(tokens, { method: "DELETE", headers: { ...headers, Authorization: `Bearer ${token}` } });
  }
}

/** Where version `version` goes. crates.io first: it is the strictest, so a refusal stops the rest. */
function destinations(root: string, version: string, tag: string, notes: string): Destination[] {
  const must = (cmd: string, args: string[], env: Record<string, string> = {}) => {
    const r = run(cmd, args, { cwd: root, env });
    console.log(r.output.trim());
    if (r.status !== 0) throw new Error(`${cmd} failed (${r.status})`);
  };
  const files = (dir: string) => readdirSync(join(root, "dist", dir)).map((f) => join("dist", dir, f));
  const wheels = files("pypi");
  return [
    {
      name: "crates.io",
      published: () => exists(`https://crates.io/api/v1/crates/clerical/${version}`),
      publish: () => withCratesToken((token) => must("cargo", ["publish", "--locked"], { CARGO_REGISTRY_TOKEN: token })),
    },
    {
      name: "PyPI",
      // One upload per wheel, so the version can be there with some of them missing.
      published: async () => {
        const r = await fetch(`https://pypi.org/pypi/clerical/${version}/json`, { headers });
        if (r.status === 404) return false;
        const { urls } = (await json(r, "reading PyPI")) as unknown as { urls: unknown[] };
        return urls.length === wheels.length;
      },
      publish: async () => must("uv", ["publish", "--trusted-publishing", "always", "--check-url", "https://pypi.org/simple/", ...wheels]),
    },
    ...npmNames.map((name) => ({
      name: `npm ${name}`,
      published: () => exists(`https://registry.npmjs.org/${name.replace("/", "%2f")}/${version}`),
      // npm gets its token for the job's identity by itself.
      publish: async () => must("npm", ["publish", "--access", "public", `./${join("dist", "npm", tarball(name, version))}`]),
    })),
    {
      name: "GitHub release",
      published: async () => run("gh", ["release", "view", tag, "--json", "tagName"], { cwd: root }).status === 0,
      publish: async () => must("gh", ["release", "create", tag, "--verify-tag", "--title", `clerical ${version}`, "--notes", notes]),
    },
  ];
}

async function publish(root: string, args: string[]): Promise<void> {
  const version = cargoVersion(readFileSync(join(root, "Cargo.toml"), "utf8"));
  // In the release workflow the tag that started it; by hand, the tag this version would get.
  const tag = process.env.GITHUB_REF_NAME ?? `v${version}`;
  if (!report("release-publish", checkRelease(root, tag))) return;
  const really = args.includes("--publish");
  if (really) {
    // By hand it would go around the owner's approval in the `release` environment (ADR 0003).
    if (process.env.GITHUB_ACTIONS !== "true") throw new Error("--publish works only in the release workflow; push the tag instead");
    const onMain = run("git", ["merge-base", "--is-ancestor", "HEAD", "origin/main"], { cwd: root });
    if (onMain.status !== 0) throw new Error(`${tag} is not on main: ${onMain.output.trim() || "its commit was never merged"}`);
  }
  const notes = section(readFileSync(join(root, "CHANGELOG.md"), "utf8"), version) ?? "";
  console.log(`clerical ${version}${really ? "" : " (dry run; --publish publishes)"}, with these notes:\n\n${notes}\n`);
  await publishAll(destinations(root, version, tag, notes), really, console.log);
}

if (import.meta.main) {
  const [command, ...args] = process.argv.slice(2);
  if (command === "check" && args.length === 0) report("release-check", checkRelease(repoRoot));
  else if (command === "publish" && args.every((a) => a === "--publish")) {
    await publish(repoRoot, args).catch((e: Error) => {
      console.error(`release-publish: ${e.message}`);
      process.exitCode = 1;
    });
  }
  else {
    console.error("usage: node scripts/release.ts check | publish [--publish]");
    process.exitCode = 2;
  }
}
