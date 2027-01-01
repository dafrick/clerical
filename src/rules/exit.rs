//! Exit codes.

use super::{Context, Finding, Level, Rule, UNKNOWN_FLAG, exited};

pub const UNKNOWN_FLAG_EXIT: Rule = Rule {
    id: "exit.unknown-flag",
    level: Level::Must,
    source: "https://axi.md (principle 6)",
    summary: "An unknown flag is a usage error: the command and every subcommand exit 2.",
    check: unknown_flag,
};

fn unknown_flag(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for t in cx.targets() {
        let o = cx.run(&t.args, &[UNKNOWN_FLAG], false)?;
        if !o.timed_out && o.code != Some(2) {
            let msg = format!(
                "{} with {UNKNOWN_FLAG}; an unknown flag must exit 2",
                exited(&o)
            );
            problems.push(cx.finding(&t.args, msg));
        }
    }
    Ok(problems)
}

pub const SUCCESS: Rule = Rule {
    id: "exit.success",
    level: Level::Must,
    source: "https://clig.dev/#the-basics",
    summary: "Every listed subcommand exits 0, with and without --json.",
    check: success,
};

fn success(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for args in cx.runnable().into_iter().filter(|a| !a.is_empty()) {
        for extra in [&[][..], &["--json"][..]] {
            let o = cx.run(&args, extra, false)?;
            if !o.timed_out && o.code != Some(0) {
                let with = if extra.is_empty() { "" } else { " with --json" };
                let msg = format!("{}{with}; a listed subcommand must succeed", exited(&o));
                problems.push(cx.finding(&args, msg));
                break;
            }
        }
    }
    Ok(problems)
}
