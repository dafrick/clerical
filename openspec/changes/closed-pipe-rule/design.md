## Context

ADR 0012 decides what passes. This is how the rule finds out, and how clerical itself comes to pass. What is said here
about other programs was tried on Linux; for macOS see Risks.

## Decisions

### The run

1. **The reader is gone before the command starts.** clerical makes a pipe with `std::io::pipe`, closes the read end and
   gives the command the write end as stdout. The first write then always fails, however fast the command is. Starting
   a real `head` would depend on timing and on how much the command prints. stderr is captured, and stdin is open and
   empty, as in every other run.
2. **The command gets the system's default for SIGPIPE, through what is there already.** Rust's runtime sets the signal
   to ignored in clerical, but std's `Command` sets it back to the default, both when it starts a process and when the
   helper in `src/run.rs` becomes the command. We tried this with the same two steps, in a glibc and a musl build,
   started normally and started with SIGPIPE ignored: the command saw the default each time. bash was stopped by the
   signal, and so was a `seq` inside bash. Python ignores the signal itself, and its `subprocess` sets it back for the
   programs it starts. So no new code is needed, but a test holds on to it, as std calls this a default it may change.
3. **How a run sees its output becomes one choice of three** in `Spec` (pipe, closed pipe, terminal), in place of the
   `tty` flag, so a run can't ask for two at once. `cx.run` stays as it is for the other rules. The closed-pipe run
   has its own function, and goes through the same cache.
4. **`Outcome` also holds the signal** that ended the run, from std's `ExitStatusExt`.

### The judgment

5. **What runs:** the bare command, each listed command that can run without arguments, and `--help` of each of them and
   of those with `needs_args`. `--json` is left out: it mostly prints through the same code. Each is judged only if its
   normal run exits 0. At most one failure is reported per command, as `out.no-ansi` does, and it names the run.
6. **"No error" compares the words of stderr, not the bytes.** A line counts only if the normal run printed no line like
   it. To compare, clerical:
   - splits stderr at line ends and carriage returns, which progress bars use;
   - drops every word with a digit in it and the word after it, then everything but letters. So `took 900 ms` equals
     `took 1 s`, `1 file` equals `3 files`, and times, IDs, percentages and bars drop out;
   - ignores order and repeats, and accepts the start of a line from the normal run, as the signal can cut a line short.

   We tried this on such lines and on the errors that Python, bash, Node and Rust programs print: none of the first were
   reported, all of the second were. Other ways we looked at:
   - *the same bytes*: fails any tool that prints a time;
   - *the number of lines*: progress prints more or fewer lines each time;
   - *known words such as "Broken pipe"*: misses an error in the tool's own words.
7. **A run that hangs on the closed pipe fails only this rule.** `input.no-prompt` skips it: the normal run ended, so
   the command was not waiting for an answer. The `rules` spec says so now.
8. **The failure says** how the run ended and, if there was one, which line on stderr was new (the one that mentions a
   pipe, else the first), and that the command must stop quietly. The rule's summary recommends exit 0, and its source
   link is ADR 0012.

### clerical's own output

9. **One function for stdout and one for stderr** in `src/output.rs`, used by every output path: the results, the
   errors, and what clap prints for `--help` and `--version`. They use no `println!` or `eprintln!`, which crash when
   the write fails. We saw exit 101 in every path, and also when only stderr is closed.
   - stdout: a closed pipe is ignored. Any other failure, such as a full disk, prints one line on stderr and exits 1.
   - stderr: a failure is ignored, as there is nowhere left to say it.
10. **clerical keeps the exit code it would have had.** A check that passed exits 0. One with failures still exits 1 and
    a usage error 2, as otherwise `clerical check … | head` would turn a red check green in a script with `pipefail`.
    That is the same line the rule draws: it judges only commands that succeed.
11. **clippy's `print_stdout` and `print_stderr` are turned on as errors** in `Cargo.toml`, so a new `println!` can't
    bring the crash back (ADR 0002).

### The tests

12. **The fixture gets one fault for each way to fail:** a message on stderr, a wrong exit code, a hang, and a message
    only for `--help`. With such a fault the script collects its own normal output and then prints it with SIGPIPE
    ignored, so all other rules still pass; we tried that with the 15 rules of today.
13. **The ways to pass are small `sh -c` scripts in `tests/rules.rs`**, not more switches in the fixture: exit 0, exit
    141, stderr that changes from run to run, and a command that fails anyway. The fixture itself is stopped by SIGPIPE.

## Risks / Trade-offs

- **Words that change by nature:** a tool that prints a random word without digits, or a warning only now and then, can
  fail wrongly. We accept that: it is rare for a command that succeeds, and the rule can be turned off with a reason.
- **An error that hides:** one whose line is the start of a line the normal run prints too is missed. The rule
  still fails if the exit code is wrong.
- **A blocked signal:** if the program that starts clerical *blocks* SIGPIPE (not the same as ignoring it), the checked
  command inherits that, and then bash and `seq` print an error. Undoing it needs unsafe code or a new dependency. It is
  rare, so we leave it.
- **Little output:** a command that prints nothing, or never looks whether its writes worked, passes. Both are quiet.
- **macOS:** the read end, the signal and its number work the same by the standard, and std has the same reset in its
  macOS code, but we had no Mac to try it on. CI's macOS job runs the built clerical against itself, which covers the
  new rule and decision 9. The tests need Linux.
