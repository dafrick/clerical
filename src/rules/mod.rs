//! The rules, one file per area. Each is a [`Rule`]: an ID, a level, a source, a summary and a check over a
//! [`Context`]. To add one, follow "Adding a rule" in CONTRIBUTING.md: the failing test first, then the constant and
//! its check in the file of its area, then its line in [`RULES`].

mod err;
mod exit;
mod help;
mod home;
mod input;
mod list;
mod out;
mod proc;

use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use crate::config::{Config, ListEntry};
use crate::run::{Outcome, Runner, Spec, Stdout};

pub use proc::teardown;

/// The rules in the order they run. `input.no-prompt` runs late, so it sees every run the others made;
/// `proc.no-leftover` runs last, after the teardown.
pub static RULES: &[Rule] = &[
    exit::UNKNOWN_FLAG_EXIT,
    exit::SUCCESS,
    out::JSON_VALID,
    out::TOON_VALID,
    out::STDOUT_DATA,
    err::STRUCTURED,
    out::NO_ANSI,
    out::CLOSED_PIPE,
    help::EXAMPLE,
    home::BARE_RUN,
    list::EMPTY_STATE,
    list::FIELDS,
    list::TRUNCATE,
    list::TOTALS,
    input::NO_PROMPT,
    proc::NO_LEFTOVER,
];

/// A flag no command has; every command must reject it.
pub const UNKNOWN_FLAG: &str = "--clerical-no-such-flag";

/// The source of a rule that settles a conflict between clig.dev and AXI, or adds to them: our own record.
const GUIDE: &str = "https://github.com/dafrick/clerical/blob/main/docs/adrs/0008-follow-clig-dev-with-axi-on-top.md";

/// The requirement level the rule has in its source. Every rule left on blocks, whatever its level.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Must,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Must => "must",
        }
    }
}

/// A rule is public by its ID: configs turn rules off by it, so an ID never changes its meaning (ADR 0009).
pub struct Rule {
    /// `<area>.<what>`; the area is the file the rule is in.
    pub id: &'static str,
    pub level: Level,
    /// A link to what asks for it.
    pub source: &'static str,
    pub summary: &'static str,
    /// Runs the command through the context and returns what broke the rule. `Err` only when clerical cannot go on.
    pub check: fn(&mut Context) -> Result<Vec<Finding>, String>,
}

/// One way the checked command broke the rule that returned it.
#[derive(Debug)]
pub struct Finding {
    pub command: String,
    pub message: String,
}

pub fn find(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.id == id)
}

/// One command to check: the bare command (no args) or a listed subcommand.
struct Target {
    args: Vec<String>,
    /// Only `--help` and the unknown-flag run apply.
    needs_args: bool,
}

/// What the rules share: the runner, the config and the outcomes of runs so far, so each run happens once.
pub struct Context<'a> {
    pub runner: &'a Runner,
    pub config: &'a Config,
    cache: HashMap<Spec, Outcome>,
    /// Every run so far, in order.
    order: Vec<Spec>,
}

impl<'a> Context<'a> {
    pub fn new(runner: &'a Runner, config: &'a Config) -> Context<'a> {
        Context {
            runner,
            config,
            cache: HashMap::new(),
            order: Vec::new(),
        }
    }

    fn run(&mut self, args: &[String], extra: &[&str], tty: bool) -> Result<Outcome, String> {
        let stdout = if tty { Stdout::Terminal } else { Stdout::Pipe };
        self.run_to(stdout, args, extra)
    }

    /// Like `run` without a terminal, but the reader of stdout has already left.
    fn run_unread(&mut self, args: &[String], extra: &[&str]) -> Result<Outcome, String> {
        self.run_to(Stdout::ClosedPipe, args, extra)
    }

    fn run_to(&mut self, to: Stdout, args: &[String], extra: &[&str]) -> Result<Outcome, String> {
        let mut args = args.to_vec();
        args.extend(extra.iter().map(|s| s.to_string()));
        // In a terminal, NO_COLOR is always set, so color there is a failure too.
        let spec = Spec {
            args,
            stdout: to,
            no_color: to == Stdout::Terminal,
        };
        if let Some(outcome) = self.cache.get(&spec) {
            return Ok(outcome.clone());
        }
        let outcome = self.runner.run(&spec)?;
        self.cache.insert(spec.clone(), outcome.clone());
        self.order.push(spec);
        Ok(outcome)
    }

    fn targets(&self) -> Vec<Target> {
        let mut targets = vec![Target {
            args: Vec::new(),
            needs_args: false,
        }];
        targets.extend(self.config.command.iter().map(|c| Target {
            args: c.args.clone(),
            needs_args: c.needs_args,
        }));
        targets
    }

    fn runnable(&self) -> Vec<Vec<String>> {
        self.targets()
            .into_iter()
            .filter(|t| !t.needs_args)
            .map(|t| t.args)
            .collect()
    }

    fn finding(&self, args: &[String], message: String) -> Finding {
        Finding {
            command: self.runner.display(args),
            message,
        }
    }

    fn lists(&self) -> &'a [ListEntry] {
        &self.config.list
    }
}

fn exited(o: &Outcome) -> String {
    match (o.code, o.signal) {
        (Some(code), _) => format!("exited {code}"),
        (None, Some(signal)) => format!("was killed by signal {signal}"),
        (None, None) => "was killed by a signal".to_owned(),
    }
}

/// Lines with text in them.
fn lines(text: &str) -> usize {
    text.lines().filter(|l| !l.trim().is_empty()).count()
}

/// Parse TOON; `Ok` only for an object or a list (data), not a lone string.
fn toon_data(text: &str) -> Result<Value, String> {
    let value: Value = toon_format::decode_strict(text.trim_end()).map_err(|e| e.to_string())?;
    match value {
        Value::Object(_) | Value::Array(_) => Ok(value),
        _ => Err("it is plain text, not an object or a list".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_named_area_dot_what() {
        let mut seen = std::collections::HashSet::new();
        for rule in RULES {
            assert!(seen.insert(rule.id), "{} is listed twice", rule.id);
            let word =
                |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c == '-');
            let parts: Vec<&str> = rule.id.split('.').collect();
            assert!(
                parts.len() == 2 && parts.iter().all(|p| word(p)),
                "{} is not named area.what",
                rule.id
            );
        }
    }

    #[test]
    fn every_rule_links_to_its_source_and_has_a_one_sentence_summary() {
        for rule in RULES {
            assert!(rule.source.starts_with("https://"), "{}: source", rule.id);
            assert!(rule.summary.ends_with('.'), "{}: summary", rule.id);
        }
    }
}
