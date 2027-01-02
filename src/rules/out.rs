//! What a run prints: JSON, TOON, data on stdout, no color codes where they do not belong.

use serde_json::Value;

use super::{Context, Finding, Level, Rule, exited, lines, toon_data};
use crate::run::SIGPIPE;

pub const JSON_VALID: Rule = Rule {
    id: "out.json-valid",
    level: Level::Must,
    source: "https://clig.dev/#output",
    summary: "--json prints valid JSON on stdout, with and without a terminal.",
    check: json_valid,
};

fn json_valid(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for args in cx.runnable() {
        for (tty, place) in [(false, "without a terminal"), (true, "in a terminal")] {
            let o = cx.run(&args, &["--json"], tty)?;
            if o.timed_out {
                continue;
            }
            if let Err(e) = serde_json::from_str::<Value>(o.stdout.trim()) {
                let msg = format!("--json printed invalid JSON {place}: {e}");
                problems.push(cx.finding(&args, msg));
                break;
            }
        }
    }
    Ok(problems)
}

pub const TOON_VALID: Rule = Rule {
    id: "out.toon-valid",
    level: Level::Must,
    source: "https://axi.md (principle 1)",
    summary: "Without a terminal, output is TOON that parses to an object or a list, not plain text.",
    check: toon_valid,
};

fn toon_valid(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for args in cx.runnable() {
        let o = cx.run(&args, &[], false)?;
        if o.timed_out || o.stdout.trim().is_empty() {
            continue;
        }
        if let Err(e) = toon_data(&o.stdout) {
            let msg = format!("output without a terminal is not TOON: {e}");
            problems.push(cx.finding(&args, msg));
        }
    }
    Ok(problems)
}

pub const STDOUT_DATA: Rule = Rule {
    id: "out.stdout-data",
    level: Level::Must,
    source: "https://clig.dev/#the-basics",
    summary: "Data goes to stdout: a successful run prints something there and puts no JSON data on stderr.",
    check: stdout_data,
};

fn stdout_data(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for args in cx.runnable() {
        for extra in [&[][..], &["--json"][..]] {
            let o = cx.run(&args, extra, false)?;
            if o.timed_out || o.code != Some(0) {
                continue;
            }
            let with = if extra.is_empty() { "" } else { " with --json" };
            let msg = if o.stdout.trim().is_empty() {
                let n = lines(&o.stderr);
                Some(format!(
                    "printed nothing on stdout{with} ({n} lines on stderr); data must go to stdout"
                ))
            } else if matches!(
                serde_json::from_str::<Value>(o.stderr.trim()),
                Ok(Value::Object(_) | Value::Array(_))
            ) {
                Some(format!(
                    "printed JSON data on stderr{with}; stderr is for messages"
                ))
            } else {
                None
            };
            if let Some(msg) = msg {
                problems.push(cx.finding(&args, msg));
                break;
            }
        }
    }
    Ok(problems)
}

pub const NO_ANSI: Rule = Rule {
    id: "out.no-ansi",
    level: Level::Must,
    source: "https://clig.dev/#output",
    summary: "No ANSI escape codes without a terminal, nor in a terminal with NO_COLOR set.",
    check: no_ansi,
};

fn no_ansi(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for t in cx.targets() {
        let mut runs: Vec<(&[&str], bool, &str)> =
            vec![(&["--help"], false, "in --help without a terminal")];
        if !t.needs_args {
            runs.push((&[], false, "without a terminal"));
            runs.push((&["--json"], false, "with --json without a terminal"));
            runs.push((&[], true, "in a terminal with NO_COLOR set"));
        }
        for (extra, tty, place) in runs {
            let o = cx.run(&t.args, extra, tty)?;
            if o.stdout.contains('\x1b') || o.stderr.contains('\x1b') {
                let msg = format!("printed ANSI escape codes {place}");
                problems.push(cx.finding(&t.args, msg));
                break;
            }
        }
    }
    Ok(problems)
}

pub const CLOSED_PIPE: Rule = Rule {
    id: "out.closed-pipe",
    level: Level::Must,
    source: "https://github.com/dafrick/clerical/blob/main/docs/adrs/0012-a-closed-pipe-is-a-quiet-stop.md",
    summary: "A command whose reader leaves early (`| head`) stops without an error: best with exit 0, or by SIGPIPE (141).",
    check: closed_pipe,
};

fn closed_pipe(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for t in cx.targets() {
        let bare = (!t.needs_args).then_some(&[][..]);
        for extra in bare.into_iter().chain([&["--help"][..]]) {
            let normal = cx.run(&t.args, extra, false)?;
            if normal.code != Some(0) {
                continue;
            }
            let o = cx.run_unread(&t.args, extra)?;
            let quiet_end = matches!(o.code, Some(0 | 141)) || o.signal == Some(SIGPIPE);
            let error = new_line(&normal.stderr, &o.stderr);
            if quiet_end && error.is_none() {
                continue;
            }
            let end = if o.timed_out {
                "was still running at the timeout".to_owned()
            } else {
                exited(&o)
            };
            let run = if extra.is_empty() { "it" } else { "--help" };
            let printed = error.map_or(String::new(), |l| format!(" and printed {l:?} on stderr"));
            let msg =
                format!("with a closed pipe as stdout, {run} {end}{printed}; it must stop quietly");
            problems.push(cx.finding(&t.args, msg));
            break;
        }
    }
    Ok(problems)
}

/// A line of `unread` that `normal` has nothing like: one that mentions a pipe, else the first. The start of a normal
/// line is like it, as a signal can cut a line short.
fn new_line<'a>(normal: &str, unread: &'a str) -> Option<&'a str> {
    let known: Vec<String> = stderr_lines(normal).map(steady_words).collect();
    let new: Vec<&str> = stderr_lines(unread)
        .filter(|line| {
            let words = steady_words(line);
            !known.iter().any(|k| k.starts_with(&words)) && !words.is_empty()
        })
        .collect();
    new.iter()
        .find(|l| l.to_lowercase().contains("pipe"))
        .or(new.first())
        .copied()
}

/// Progress output ends its lines with a carriage return.
fn stderr_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(['\n', '\r']).map(str::trim)
}

/// What stays the same in a line from run to run: the letters of its words, without numbers, times and IDs (words with
/// a digit) and the word after each, which can change with it (`900 ms` and `1 s`, `1 file` and `2 files`).
fn steady_words(line: &str) -> String {
    let mut words = Vec::new();
    let mut after_number = false;
    for word in line.split_whitespace() {
        if word.chars().any(char::is_numeric) {
            after_number = true;
            continue;
        }
        let letters: String = word.chars().filter(|c| c.is_alphabetic()).collect();
        if letters.is_empty() {
            continue;
        }
        if !after_number {
            words.push(letters);
        }
        after_number = false;
    }
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::new_line;

    #[test]
    fn stderr_that_changes_by_nature_is_not_new() {
        for (normal, unread) in [
            ("", ""),
            ("took 900 ms\n", "took 1 s\n"),
            ("read 1 file\n", "read 3 files\n"),
            (
                "2027-01-02T10:00:00Z INFO id=a8f3\n",
                "2027-01-02T10:00:03Z INFO id=99c0\n",
            ),
            ("[##--] 50%\r[####] 100%\n", "[#---] 10%\r"),
            ("one\ntwo\n", "two\none\none\n"),
            ("Loading the items ... done\n", "Loading the"),
        ] {
            assert_eq!(new_line(normal, unread), None, "{normal:?}, {unread:?}");
        }
    }

    #[test]
    fn an_error_is_new_and_the_line_about_the_pipe_is_shown() {
        for (normal, unread, shown) in [
            ("", "error 32\n", "error 32"),
            (
                "",
                "Exception ignored while flushing sys.stdout:\nBrokenPipeError: [Errno 32] Broken pipe\n",
                "BrokenPipeError: [Errno 32] Broken pipe",
            ),
            (
                "took 1 s\n",
                "took 2 s\nx: line 1: echo: write error: Broken pipe\n",
                "x: line 1: echo: write error: Broken pipe",
            ),
            (
                "working...",
                "working...Error: write EPIPE",
                "working...Error: write EPIPE",
            ),
            (
                "",
                "cannot write the output\nstopping\n",
                "cannot write the output",
            ),
        ] {
            assert_eq!(new_line(normal, unread), Some(shown), "{unread:?}");
        }
    }
}
