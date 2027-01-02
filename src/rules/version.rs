//! What the version flags print.

use super::{Context, Finding, Level, Rule, exited};
use crate::run::Outcome;

pub const BARE: Rule = Rule {
    id: "version.bare",
    level: Level::Must,
    source: "https://axi.md (principle 10)",
    summary: "--version exits 0 and prints only the version number, and so does -V where it shows the version.",
    check: bare,
};

/// `-V` runs only once `--version` is right: before that there is no number to look for in what it prints.
fn bare(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let long = cx.run(&[], &["--version"], false)?;
    if long.timed_out {
        return Ok(Vec::new());
    }
    let number = without_newline(&long.stdout);
    let msg = if long.code != Some(0) {
        format!("{}; it must exit 0 and print the version", exited(&long))
    } else if !is_version(number) || !long.stderr.is_empty() {
        format!(
            "printed {}; it must print only the version number, on stdout",
            printed(&long)
        )
    } else {
        let short = cx.run(&[], &["-V"], false)?;
        if !shows_version(&short, number) || prints_only(&short, number) {
            return Ok(Vec::new());
        }
        let msg = format!(
            "printed {}; it must print only {number:?}, as --version does",
            printed(&short)
        );
        return Ok(vec![cx.finding(&["-V".to_owned()], msg)]);
    };
    Ok(vec![cx.finding(&["--version".to_owned()], msg)])
}

/// One word that starts with a digit, or `v` and a digit. Loose on purpose: tools number their releases in many ways.
fn is_version(text: &str) -> bool {
    let number = text.strip_prefix('v').unwrap_or(text);
    number.starts_with(|c: char| c.is_ascii_digit())
        && number
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-+_~!".contains(c))
}

/// Whether a `-V` run shows the version, and does not mean something else: it succeeds and all it prints is one line
/// with the number in it, not as part of a longer number.
fn shows_version(o: &Outcome, number: &str) -> bool {
    let number = number.strip_prefix('v').unwrap_or(number);
    let mut lines = o
        .stdout
        .lines()
        .chain(o.stderr.lines())
        .filter(|l| !l.trim().is_empty());
    let (Some(line), None) = (lines.next(), lines.next()) else {
        return false;
    };
    o.code == Some(0)
        && line.match_indices(number).any(|(at, found)| {
            let before = line[..at].chars().next_back();
            let after = line[at + found.len()..].chars().next();
            !before.is_some_and(|c| c.is_ascii_digit() || c == '.')
                && !after.is_some_and(|c| c.is_ascii_digit())
        })
}

fn prints_only(o: &Outcome, number: &str) -> bool {
    without_newline(&o.stdout) == number && o.stderr.is_empty()
}

fn without_newline(text: &str) -> &str {
    text.strip_suffix('\n').unwrap_or(text)
}

/// What a run printed, for a message.
fn printed(o: &Outcome) -> String {
    let stdout = without_newline(&o.stdout);
    let stderr = without_newline(&o.stderr);
    if o.stderr.is_empty() {
        format!("{stdout:?}")
    } else {
        format!("{stdout:?} on stdout and {stderr:?} on stderr")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_one_word_that_starts_with_a_digit() {
        for text in [
            "1.2.0",
            "v1.2.0",
            "1.2",
            "1.2.0-rc.1+build.5",
            "2026.12.16",
            "2026-12-16",
            "1.2.0rc1",
            "1.2.dev3+gabc",
            "1!2.0.post1",
            "1.0~rc1",
            "692",
        ] {
            assert!(is_version(text), "{text:?} is a version");
        }
        for text in [
            "",
            "v",
            "dev",
            "mytool 1.2.0",
            "mytool-1.2.0",
            "version1",
            "1.2.0 (abc)",
            "1.2.0,",
            "\"1.2.0\"",
            " 1.2.0",
            "1.2.0\n",
            "1.2.0\nmore",
            "\x1b[1m1.2.0\x1b[0m",
        ] {
            assert!(!is_version(text), "{text:?} is not a version");
        }
    }

    /// Whether a `-V` run fails the rule for a tool whose `--version` prints `number`.
    fn short_fails(number: &str, code: i32, stdout: &str, stderr: &str) -> bool {
        let o = Outcome {
            code: Some(code),
            stdout: stdout.to_owned(),
            stderr: stderr.to_owned(),
            timed_out: false,
        };
        shows_version(&o, number) && !prints_only(&o, number)
    }

    #[test]
    fn short_v_fails_when_it_shows_the_version_differently() {
        assert!(short_fails("1.2.0", 0, "mytool 1.2.0\n", ""));
        assert!(short_fails("1.2.0", 0, "mytool-1.2.0\n", ""));
        assert!(short_fails("1.2.0", 0, "v1.2.0\n", ""));
        assert!(short_fails("v1.2.0", 0, "1.2.0\n", ""));
        assert!(short_fails("1.2.0", 0, "", "1.2.0\n"));
    }

    #[test]
    fn short_v_passes_when_it_is_right_or_means_something_else() {
        let passes = |code, stdout, stderr| !short_fails("1.2.0", code, stdout, stderr);
        assert!(passes(0, "1.2.0\n", ""), "the same");
        assert!(passes(2, "", "unknown flag -V\n"), "not accepted");
        assert!(passes(2, "mytool 1.2.0\n", ""), "an error");
        assert!(passes(0, "", ""), "prints nothing");
        assert!(passes(0, "status: ok\n", ""), "a status");
        assert!(
            passes(0, "mytool 1.2.0\nUsage: mytool\n", ""),
            "the help, or a banner"
        );
        assert!(passes(0, "mytool 1.3.0\n", ""), "another number");
        assert!(passes(0, "mytool 11.2.0\n", ""), "a longer number");
        assert!(passes(0, "mytool 1.2.01\n", ""), "a longer number");
    }
}
