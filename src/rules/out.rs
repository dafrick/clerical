//! What a run prints: JSON, TOON, data on stdout, no color codes where they do not belong.

use serde_json::Value;

use super::{Context, Finding, Level, Rule, lines, toon_data};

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
