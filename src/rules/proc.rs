//! Processes left behind.

use super::{Context, Finding, GUIDE, Level, Rule, exited};

pub const NO_LEFTOVER: Rule = Rule {
    id: "proc.no-leftover",
    level: Level::Must,
    source: GUIDE,
    summary: "After the teardown, no process from a run (its session, process group or marker) is still running.",
    check: no_leftover,
};

/// Runs the teardown, then looks for processes any run left behind and stops them.
fn no_leftover(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = teardown(cx)?;
    match cx.runner.leftovers() {
        Ok(left) => {
            for (pid, cmdline) in left {
                let msg = format!("process {pid} ({cmdline}) was still running after the teardown");
                problems.push(cx.finding(&[], msg));
            }
        }
        Err(e) => {
            let msg = format!("{e}; turn proc.no-leftover off in the config with a reason");
            problems.push(cx.finding(&[], msg));
        }
    }
    cx.runner.stop_leftovers();
    Ok(problems)
}

/// Run the config's teardown command, if any. A failure of it is a finding of `proc.no-leftover`.
pub fn teardown(cx: &mut Context) -> Result<Vec<Finding>, String> {
    if cx.config.teardown.is_empty() {
        return Ok(Vec::new());
    }
    let o = cx.runner.run_other(&cx.config.teardown)?;
    if o.code == Some(0) {
        return Ok(Vec::new());
    }
    let shown = cx.config.teardown.join(" ");
    let what = if o.timed_out {
        "did not finish".to_owned()
    } else {
        exited(&o)
    };
    Ok(vec![Finding {
        command: shown,
        message: format!("the teardown {what}"),
    }])
}
