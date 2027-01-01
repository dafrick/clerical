// Helpers for the scripts that run a program (just, git, gh): run it and report its failures by name
// (ADR 0002: the strongest tool first, scripts only around it).
import { spawnSync } from "node:child_process";
import { formatProblem } from "./repo.ts";
import type { Problem } from "./repo.ts";

/** A problem found by a tool, with the tool's own output, which names the files and lines. */
export interface ToolProblem extends Problem {
  output?: string;
}

/** The result of running a command: its exit status and everything it printed. */
export interface RunResult {
  status: number;
  output: string;
  stdout: string;
}

/**
 * `process.env` without any GIT_* variable. Git exports GIT_DIR, GIT_INDEX_FILE, GIT_CONFIG_PARAMETERS and more to hooks,
 * and a user may export them; a child that inherits them works on that repository instead of the one in its own
 * folder. Everything that starts a program on a given folder (`run`, the fixtures) uses this.
 */
export function cleanGitEnv(): NodeJS.ProcessEnv {
  return Object.fromEntries(Object.entries(process.env).filter(([k]) => !k.startsWith("GIT_")));
}

/**
 * Runs `cmd` with an argument list (never a shell string) and returns its status and combined output.
 * `env` is added to this process's environment without its GIT_* variables. A missing program is reported as status 127 with a message that says which one.
 */
export function run(cmd: string, args: string[], opts: { cwd: string; env?: Record<string, string> }): RunResult {
  const r = spawnSync(cmd, args, {
    cwd: opts.cwd,
    env: { ...cleanGitEnv(), ...opts.env },
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (r.error) {
    const missing = (r.error as NodeJS.ErrnoException).code === "ENOENT";
    const output = missing ? `${cmd} not found; enter the dev shell (nix develop)` : String(r.error);
    return { status: 127, output, stdout: "" };
  }
  return { status: r.status ?? 1, output: `${r.stdout}${r.stderr}`, stdout: r.stdout };
}

/** Prints each problem's tool output, then the problem lines, and sets the exit code; true when none. */
export function reportTool(check: string, problems: ToolProblem[], notes: string[] = []): boolean {
  for (const n of notes) console.log(n);
  for (const p of problems) {
    if (p.output) console.error(p.output.trimEnd());
  }
  for (const p of problems) console.error(formatProblem(p));
  if (problems.length > 0) {
    console.error(`${check}: ${problems.length} problem${problems.length === 1 ? "" : "s"}`);
    process.exitCode = 1;
    return false;
  }
  console.log(`${check}: ok`);
  return true;
}
