//! What the bare command shows.

use super::{Context, Finding, Level, Rule, exited};

pub const BARE_RUN: Rule = Rule {
    id: "home.bare-run",
    level: Level::Must,
    source: "https://axi.md (principle 8)",
    summary: "The bare command exits 0 and shows a home view (status, next commands), not its help or a usage line.",
    check: home_view,
};

/// A home view exits 0, is not the help, and has a line that is not a usage line.
fn home_view(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let bare = cx.run(&[], &[], false)?;
    let help = cx.run(&[], &["--help"], false)?;
    if bare.timed_out {
        return Ok(Vec::new());
    }
    let content = bare
        .stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.to_lowercase().starts_with("usage"))
        .count();
    let msg = if bare.code != Some(0) {
        format!("{} when run bare; it must show a home view", exited(&bare))
    } else if bare.stdout.trim() == help.stdout.trim() && !help.stdout.trim().is_empty() {
        "printed its help when run bare; it must show a home view (status, next commands)"
            .to_owned()
    } else if content == 0 {
        "printed nothing but a usage line when run bare; it must show a home view (status, next commands)".to_owned()
    } else {
        return Ok(Vec::new());
    };
    Ok(vec![cx.finding(&[], msg)])
}
