//! Waiting for input.

use super::{Context, Finding, Level, Rule};

pub const NO_PROMPT: Rule = Rule {
    id: "input.no-prompt",
    level: Level::Must,
    source: "https://clig.dev/#interactivity",
    summary: "Never waits for input: every run ends before the timeout, with stdin an open, empty pipe or a terminal.",
    check: no_prompt,
};

/// Every run that timed out fails, whichever rule made it. The rule's own runs cover each target without a
/// terminal and in one, with and without `--json`, so a prompt is caught even when other rules are off.
fn no_prompt(cx: &mut Context) -> Result<Vec<Finding>, String> {
    for t in cx.targets() {
        if t.needs_args {
            cx.run(&t.args, &["--help"], false)?;
        } else {
            for extra in [&[][..], &["--json"][..]] {
                cx.run(&t.args, extra, false)?;
                cx.run(&t.args, extra, true)?;
            }
        }
    }
    let secs = cx.config.timeout;
    let mut problems = Vec::new();
    for spec in &cx.order {
        if cx.cache[spec].timed_out {
            let place = if spec.tty {
                "in a terminal"
            } else {
                "without a terminal"
            };
            let msg = format!("still running after {secs}s {place}; it must not wait for input");
            problems.push(cx.finding(&spec.args, msg));
        }
    }
    Ok(problems)
}
