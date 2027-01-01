//! How a failure is reported.

use serde_json::Value;

use super::{Context, Finding, GUIDE, Level, Rule, UNKNOWN_FLAG, lines, toon_data};

pub const STRUCTURED: Rule = Rule {
    id: "err.structured",
    level: Level::Must,
    source: GUIDE,
    summary: "A failure prints a structured error (an `error` field) on stdout in the selected format, and one line on stderr.",
    check: structured_error,
};

fn structured_error(cx: &mut Context) -> Result<Vec<Finding>, String> {
    let mut problems = Vec::new();
    for t in cx.targets() {
        for (extra, format) in [
            (&[UNKNOWN_FLAG][..], "TOON"),
            (&["--json", UNKNOWN_FLAG][..], "JSON"),
        ] {
            let o = cx.run(&t.args, extra, false)?;
            if o.timed_out || o.code == Some(0) {
                continue;
            }
            let parsed = if format == "JSON" {
                serde_json::from_str::<Value>(o.stdout.trim()).ok()
            } else {
                toon_data(&o.stdout).ok()
            };
            let stderr_lines = lines(&o.stderr);
            let msg = if !parsed.as_ref().is_some_and(has_error_field) {
                Some(format!(
                    "on failure ({UNKNOWN_FLAG}), stdout holds no {format} object with an `error` field"
                ))
            } else if stderr_lines != 1 {
                Some(format!(
                    "on failure ({UNKNOWN_FLAG}), printed {stderr_lines} lines on stderr; expected one"
                ))
            } else {
                None
            };
            if let Some(msg) = msg {
                problems.push(cx.finding(&t.args, msg));
                break;
            }
        }
    }
    Ok(problems)
}

fn has_error_field(value: &Value) -> bool {
    value
        .as_object()
        .and_then(|o| o.get("error"))
        .is_some_and(|e| !e.is_null())
}
