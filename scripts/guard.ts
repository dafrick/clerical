// `node scripts/guard.ts <command> [args...]`: runs a command and fails when it leaves a process running or anything
// in its temporary folder. `just test` runs the tests through it: clerical starts and stops other programs, so a test
// that leaks one is a bug in clerical or in the test. Linux only; elsewhere no process is ever found.
import { spawn } from "node:child_process";
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { constants } from "node:os";
import { processesUsing, stopAll } from "./lib/leftovers.ts";

/**
 * Runs `command` with a TMPDIR of its own, then fails (exit 1, or the command's own failure) when any process whose
 * environment names that folder is left, and stops those, or when anything is left in the folder. Everything the
 * command starts inherits TMPDIR, and an environment is fixed when a program starts, so this finds only what this run
 * left. Ctrl-C reaches the command from the terminal; SIGTERM and SIGHUP are passed on to it.
 */
export async function guard(command: string, args: string[], env: NodeJS.ProcessEnv): Promise<number> {
  const run = mkdtempSync("/tmp/clerical-run-");
  try {
    const child = spawn(command, args, { stdio: "inherit", env: { ...env, TMPDIR: run } });
    const pass = (signal: NodeJS.Signals) => () => child.kill(signal);
    const handlers = { SIGINT: () => {}, SIGTERM: pass("SIGTERM"), SIGHUP: pass("SIGHUP") } as const;
    for (const [signal, handler] of Object.entries(handlers)) process.on(signal, handler);
    const status = await new Promise<number>((done) => {
      child.on("error", (e) => {
        console.error(`${command}: ${e.message}`);
        done(127);
      });
      child.on("exit", (code, signal) => done(code ?? 128 + (signal ? constants.signals[signal] : 0)));
    });
    for (const [signal, handler] of Object.entries(handlers)) process.off(signal, handler);
    let failed = false;
    const left = processesUsing(run);
    if (left.length > 0) {
      for (const p of left) console.error(`leftover process ${p.pid}: ${p.command}`);
      console.error(`${command} left ${left.length} process${left.length === 1 ? "" : "es"} running when it ended; stopping them`);
      for (const p of await stopAll(() => processesUsing(run))) console.error(`leftover process ${p.pid} would not stop: ${p.command}`);
      failed = true;
    }
    const files = readdirSync(run, { withFileTypes: true }).map((e) => `${e.name}${e.isDirectory() ? "/" : ""}`).sort();
    if (files.length > 0) {
      for (const f of files) console.error(`leftover in TMPDIR: ${f}`);
      console.error(`${command} left ${files.length} entr${files.length === 1 ? "y" : "ies"} in its TMPDIR when it ended; removing ${files.length === 1 ? "it" : "them"}`);
      failed = true;
    }
    return failed ? status || 1 : status;
  } finally {
    rmSync(run, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
  }
}

if (import.meta.main) {
  const [command, ...args] = process.argv.slice(2);
  if (command) {
    process.exit(await guard(command, args, process.env));
  }
  console.error("usage: node scripts/guard.ts <command> [args...]");
  process.exit(2);
}
