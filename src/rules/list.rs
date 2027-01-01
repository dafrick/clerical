//! Commands that print a list (`[[list]]` in the config).

use serde_json::{Map, Value};

use super::{Context, Finding, Level, Rule, exited};
use crate::config::ListEntry;

pub const EMPTY_STATE: Rule = Rule {
    id: "list.empty-state",
    level: Level::Must,
    source: "https://axi.md (principle 5)",
    summary: "An empty list says so (\"0 results\" as a whole phrase), with and without a terminal.",
    check: list_empty_state,
};

fn list_empty_state(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for list in cx.lists() {
        for (tty, place) in [(false, "without a terminal"), (true, "in a terminal")] {
            let o = cx.run(&list.empty_args, &[], tty)?;
            if o.timed_out {
                continue;
            }
            let msg = if o.code != Some(0) {
                Some(format!("{} for an empty list {place}", exited(&o)))
            } else if !has_phrase(&o.stdout, &list.empty_text) {
                Some(format!(
                    "an empty list does not say \"{}\" {place}",
                    list.empty_text
                ))
            } else {
                None
            };
            if let Some(msg) = msg {
                problems.push(cx.finding(&list.empty_args, msg));
                break;
            }
        }
    }
    Ok(problems)
}

pub const FIELDS: Rule = Rule {
    id: "list.fields",
    level: Level::Must,
    source: "https://axi.md (principle 2)",
    summary: "List items show a few fields by default, and --fields <a,b> shows the fields asked for.",
    check: list_fields,
};

fn list_fields(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for list in cx.lists() {
        let default = with_items(cx, list, &list.args, &[], |_, items| {
            let most = items.iter().map(Map::len).max();
            match most {
                None => Some("the list is empty; args must give a list with items".to_owned()),
                Some(n) if n > list.max_fields => Some(format!(
                    "items show {n} fields by default; at most {}",
                    list.max_fields
                )),
                _ => None,
            }
        })?;
        let fields = list.fields.join(",");
        let msg = match default {
            Some(Some(p)) => Some(p),
            None => None,
            Some(None) => with_items(cx, list, &list.args, &["--fields", &fields], |_, items| {
                items.iter().find_map(|item| {
                    let missing = list.fields.iter().find(|f| !item.contains_key(*f))?;
                    Some(format!("--fields {fields}: an item has no field {missing}"))
                })
            })?
            .flatten(),
        };
        if let Some(msg) = msg {
            problems.push(cx.finding(&list.args, msg));
        }
    }
    Ok(problems)
}

pub const TRUNCATE: Rule = Rule {
    id: "list.truncate",
    level: Level::Must,
    source: "https://axi.md (principle 3)",
    summary: "Lists cut long text by default, state its full size and mention --full, which shows all of it.",
    check: list_truncate,
};

/// Text was cut where an item's field is a longer string with `--full`. Each cut must stay within `max_text`
/// and say the full size; at least one field must be cut, or the check proves nothing.
fn list_truncate(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for list in cx.lists() {
        let args = list.long_args.clone().unwrap_or_else(|| list.args.clone());
        let short = match list_json(cx, list, &args, &[])? {
            ListRun::Data(_, items) => items,
            ListRun::Problem(p) => {
                problems.push(cx.finding(&args, p));
                continue;
            }
            ListRun::TimedOut => continue,
        };
        let msg = with_items(cx, list, &args, &["--full"], |_, full| {
            let too_long = short
                .iter()
                .flat_map(|i| i.values())
                .map(chars)
                .max()
                .unwrap_or(0);
            if too_long > list.max_text {
                return Some(format!(
                    "an item shows {too_long} characters of text by default; at most {}",
                    list.max_text
                ));
            }
            let mut cut = 0;
            for (s, f) in short.iter().zip(&full) {
                for (key, value) in s {
                    let Some(whole) = f.get(key).filter(|w| chars(w) > chars(value)) else {
                        continue;
                    };
                    cut += 1;
                    let text = value.as_str().unwrap_or("");
                    let size = chars(whole);
                    let bytes = whole.as_str().map_or(0, str::len);
                    if !text.contains(&size.to_string()) && !text.contains(&bytes.to_string()) {
                        return Some(format!(
                            "cut text in {key} does not say its full size ({size} characters)"
                        ));
                    }
                }
            }
            (cut == 0).then(|| {
                "--full shows no longer text than the default; give long_args with long text"
                    .to_owned()
            })
        })?
        .flatten();
        let msg = match msg {
            Some(m) => Some(m),
            None => {
                let plain = cx.run(&args, &[], false)?;
                (!plain.timed_out && !plain.stdout.contains("--full"))
                    .then(|| "cuts text without a terminal but does not mention --full".to_owned())
            }
        };
        if let Some(msg) = msg {
            problems.push(cx.finding(&args, msg));
        }
    }
    Ok(problems)
}

pub const TOTALS: Rule = Rule {
    id: "list.totals",
    level: Level::Must,
    source: "https://axi.md (principle 4)",
    summary: "List output includes a total, at the pointer the config names.",
    check: list_totals,
};

fn list_totals(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for list in cx.lists() {
        let msg = with_items(cx, list, &list.args, &[], |value, _| {
            (!value.pointer(&list.total).is_some_and(Value::is_number))
                .then(|| format!("--json has no total: no number at {}", list.total))
        })?
        .flatten();
        if let Some(msg) = msg {
            problems.push(cx.finding(&list.args, msg));
        }
    }
    Ok(problems)
}

/// `phrase` appears in `text`, ignoring case, not as part of a longer word or number ("10 results").
fn has_phrase(text: &str, phrase: &str) -> bool {
    let (text, phrase) = (text.to_lowercase(), phrase.to_lowercase());
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    text.match_indices(&phrase).any(|(at, _)| {
        !word(text[..at].chars().next_back()) && !word(text[at + phrase.len()..].chars().next())
    })
}

/// The result of a list command run with `--json`.
enum ListRun {
    /// The whole output and its items (at the config's `items` pointer).
    Data(Value, Vec<Map<String, Value>>),
    /// What is wrong with the output.
    Problem(String),
    /// The run timed out; `input.no-prompt` reports it.
    TimedOut,
}

fn list_json(
    cx: &mut Context,
    list: &ListEntry,
    args: &[String],
    extra: &[&str],
) -> Result<ListRun, String> {
    let mut all = vec!["--json"];
    all.extend_from_slice(extra);
    let o = cx.run(args, &all, false)?;
    let shown = all.join(" ");
    if o.timed_out {
        return Ok(ListRun::TimedOut);
    }
    if o.code != Some(0) {
        return Ok(ListRun::Problem(format!("{shown} {}", exited(&o))));
    }
    let value = match serde_json::from_str::<Value>(o.stdout.trim()) {
        Ok(v) => v,
        Err(e) => {
            return Ok(ListRun::Problem(format!(
                "{shown} printed invalid JSON: {e}"
            )));
        }
    };
    let items = match value.pointer(&list.items) {
        Some(Value::Array(a)) if a.iter().all(Value::is_object) => {
            a.iter().filter_map(|i| i.as_object().cloned()).collect()
        }
        _ => {
            let at = if list.items.is_empty() {
                "the root"
            } else {
                &list.items
            };
            return Ok(ListRun::Problem(format!(
                "{shown} has no list of objects at {at}"
            )));
        }
    };
    Ok(ListRun::Data(value, items))
}

/// Run `list_json` and hand its items to `then`, which returns a problem or `None`.
fn with_items(
    cx: &mut Context,
    list: &ListEntry,
    args: &[String],
    extra: &[&str],
    then: impl FnOnce(&Value, Vec<Map<String, Value>>) -> Option<String>,
) -> Result<Option<Option<String>>, String> {
    Ok(match list_json(cx, list, args, extra)? {
        ListRun::Data(value, items) => Some(then(&value, items)),
        ListRun::Problem(p) => Some(Some(p)),
        ListRun::TimedOut => None,
    })
}

fn chars(value: &Value) -> usize {
    match value {
        Value::String(s) => s.chars().count(),
        _ => 0,
    }
}
