//! What `--help` shows.

use super::{Context, Finding, Level, Rule, exited};

pub const EXAMPLE: Rule = Rule {
    id: "help.example",
    level: Level::Must,
    source: "https://clig.dev/#help",
    summary: "--help on the command and on every listed subcommand exits 0 and has an examples section.",
    check: help_example,
};

fn help_example(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for t in cx.targets() {
        let o = cx.run(&t.args, &["--help"], false)?;
        if o.timed_out {
            continue;
        }
        let msg = if o.code != Some(0) {
            Some(format!("--help {}; it must exit 0", exited(&o)))
        } else if !has_examples(&o.stdout) {
            Some(
                "--help on stdout has no examples section (a line starting with \"Examples\")"
                    .to_owned(),
            )
        } else {
            None
        };
        if let Some(msg) = msg {
            problems.push(cx.finding(&t.args, msg));
        }
    }
    Ok(problems)
}

/// An examples section: a line that starts with "Example" (any case), such as `Examples:` or `EXAMPLE`, with
/// an example after its colon or on the next line with text.
fn has_examples(help: &str) -> bool {
    let all: Vec<&str> = help.lines().collect();
    all.iter().enumerate().any(|(i, line)| {
        let line = line.trim();
        if !line.to_lowercase().starts_with("example") {
            return false;
        }
        let after_colon = line
            .split_once(':')
            .map(|(_, rest)| rest.trim())
            .unwrap_or("");
        !after_colon.is_empty() || all[i + 1..].iter().any(|l| !l.trim().is_empty())
    })
}
