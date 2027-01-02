//! Every rule against the fixture CLI: it passes with no fault and fails, with that rule, for each fault.
//! The fixture is `tests/fixtures/fixture-cli`; `FIXTURE_FAULT` breaks one behaviour at a time.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

const CLERICAL: &str = env!("CARGO_BIN_EXE_clerical");

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fixture-cli")
}

/// A fresh folder for one test: its config and the fixture's state.
fn scratch(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("rules-{name}-{n}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The faults whose runs wait for input, so only the timeout ends them: they get a short one. Every other run gets
/// the hang ceiling, which a passing run never waits for.
const WAIT_FOR_INPUT: [&str; 4] = ["prompt", "tty-prompt", "devtty-prompt", "closed-pipe-hang"];

/// The fixture's config with a timeout of `timeout` seconds.
fn fixture_config_with(timeout: u32, extra: &str) -> String {
    format!(
        r#"timeout = {timeout}
teardown = ["{fixture}", "stop"]

[[command]]
args = ["status"]

[[command]]
args = ["items"]

[[command]]
args = ["get"]
needs_args = true

[[list]]
args = ["items"]
empty_args = ["items", "none"]
items = "/items"
total = "/total"
fields = ["id", "title", "body"]
{extra}"#,
        fixture = fixture().display()
    )
}

struct Checked {
    code: i32,
    failed: BTreeSet<String>,
    json: Value,
}

/// Run `clerical check --json` on the fixture with an optional fault and extra config.
fn check(fault: Option<&str>, extra_config: &str) -> Checked {
    let dir = scratch(fault.unwrap_or("none"));
    let config = dir.join("clerical.toml");
    let timeout = if fault.is_some_and(|f| WAIT_FOR_INPUT.contains(&f)) {
        // timing: only the timeout ends a run that waits for input, so it is short; the fault is what is checked
        1
    } else {
        60
    };
    std::fs::write(&config, fixture_config_with(timeout, extra_config)).unwrap();
    let mut cmd = Command::new(CLERICAL);
    cmd.arg("check")
        .arg("--json")
        .arg("--config")
        .arg(&config)
        .arg("--")
        .arg(fixture());
    cmd.env("FIXTURE_STATE", &dir).env_remove("FIXTURE_FAULT");
    if let Some(fault) = fault {
        cmd.env("FIXTURE_FAULT", fault);
    }
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let json: Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("clerical --json printed invalid JSON ({e}):\n{stdout}"));
    let failed = json["failures"]
        .as_array()
        .unwrap_or_else(|| panic!("no failures array:\n{stdout}"))
        .iter()
        .map(|f| f["rule"].as_str().unwrap().to_owned())
        .collect();
    Checked {
        code: out.status.code().unwrap_or(-1),
        failed,
        json,
    }
}

/// The fault makes exactly these rules fail, and clerical exits 1.
fn fails_with(fault: &str, rules: &[&str]) {
    let got = check(Some(fault), "");
    assert_eq!(
        got.failed,
        rules.iter().map(|r| r.to_string()).collect::<BTreeSet<_>>(),
        "fault {fault}: expected only {rules:?} to fail; got {:#}",
        got.json
    );
    assert_eq!(got.code, 1, "fault {fault}: exit code");
}

/// One test per fault of the fixture, and `FAULTS`, the table of them, for `every_rule_has_a_fault_that_breaks_it`.
macro_rules! faults {
    ($($name:ident: $fault:literal => [$($rule:literal),+],)+) => {
        const FAULTS: &[(&str, &[&str])] = &[$(($fault, &[$($rule),+])),+];
        $(
            #[test]
            fn $name() {
                fails_with($fault, &[$($rule),+]);
            }
        )+
    };
}

// The fault and exactly the rules it breaks. Most break one; where a fault cannot help breaking others (help text is
// neither JSON nor TOON; an empty list has nothing to cut), they are all listed.
faults! {
    exit_unknown_flag_fails_on_exit_1: "unknown-flag-exit" => ["exit.unknown-flag"],
    exit_success_fails_when_a_listed_command_fails: "fail-status" => ["exit.success"],
    out_json_valid_fails_on_broken_json: "bad-json" => ["out.json-valid"],
    out_toon_valid_fails_on_broken_toon: "bad-toon" => ["out.toon-valid"],
    out_stdout_data_fails_when_data_goes_to_stderr: "stderr-data" => ["out.stdout-data"],
    err_structured_fails_on_a_plain_error: "unstructured-error" => ["err.structured"],
    out_no_ansi_fails_on_color_without_a_terminal: "ansi" => ["out.no-ansi"],
    out_no_ansi_fails_on_color_despite_no_color: "ansi-no-color" => ["out.no-ansi"],
    out_closed_pipe_fails_on_an_error_message: "closed-pipe-message" => ["out.closed-pipe"],
    out_closed_pipe_fails_on_an_error_message_only_in_help: "closed-pipe-help" => ["out.closed-pipe"],
    out_closed_pipe_fails_on_exit_1: "closed-pipe-exit" => ["out.closed-pipe"],
    out_closed_pipe_fails_on_a_hang: "closed-pipe-hang" => ["out.closed-pipe"],
    help_example_fails_without_an_example: "no-example" => ["help.example"],
    help_example_fails_on_the_word_without_an_examples_section: "example-word" => ["help.example"],
    home_bare_run_fails_when_the_bare_command_prints_help: "help-home" => ["home.bare-run", "out.json-valid", "out.toon-valid"],
    home_bare_run_fails_on_a_bare_usage_line: "usage-home" => ["home.bare-run"],
    list_empty_state_fails_without_zero_results: "no-empty-state" => ["list.empty-state"],
    list_empty_state_fails_on_ten_results: "ten-results" => ["list.empty-state"],
    list_fields_fails_on_too_many_default_fields: "many-fields" => ["list.fields"],
    list_fields_fails_without_a_fields_flag: "no-fields-flag" => ["list.fields"],
    list_fields_fails_when_the_default_list_is_empty: "empty-default" => ["list.fields", "list.truncate"],
    list_truncate_fails_on_untruncated_text: "no-truncate" => ["list.truncate"],
    list_truncate_fails_without_the_size: "no-size" => ["list.truncate"],
    list_totals_fails_without_a_total: "no-totals" => ["list.totals"],
    input_no_prompt_fails_on_a_prompt: "prompt" => ["input.no-prompt"],
    input_no_prompt_fails_on_a_prompt_only_in_a_terminal: "tty-prompt" => ["input.no-prompt"],
    input_no_prompt_fails_on_a_prompt_on_the_controlling_terminal: "devtty-prompt" => ["input.no-prompt"],
    proc_no_leftover_fails_when_teardown_leaves_a_process: "leftover" => ["proc.no-leftover"],
    proc_no_leftover_finds_a_process_that_cleared_its_environment: "leftover-noenv" => ["proc.no-leftover"],
}

#[test]
fn every_rule_has_a_fault_that_breaks_it() {
    let out = Command::new(CLERICAL)
        .args(["rules", "--json"])
        .output()
        .unwrap();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    for rule in json["rules"].as_array().unwrap() {
        let id = rule["id"].as_str().unwrap();
        assert!(
            FAULTS.iter().any(|(_, rules)| rules.contains(&id)),
            "{id} has no row in `faults!`: add a fault to the fixture that breaks it (CONTRIBUTING.md, Adding a rule)"
        );
    }
}

#[test]
fn fixture_without_faults_passes_every_rule() {
    let got = check(None, "");
    assert!(
        got.failed.is_empty(),
        "expected no failures; got {:#}",
        got.json
    );
    assert_eq!(got.code, 0);
    assert_eq!(got.json["total"], 0);
}

#[test]
fn a_rule_turned_off_with_a_reason_is_reported_and_not_run() {
    let got = check(
        Some("no-example"),
        "\n[off]\n\"help.example\" = \"the fixture has no examples yet\"\n",
    );
    assert!(got.failed.is_empty(), "got {:#}", got.json);
    assert_eq!(got.code, 0);
    assert_eq!(got.json["off"][0]["rule"], "help.example");
    assert_eq!(
        got.json["off"][0]["reason"],
        "the fixture has no examples yet"
    );
}

/// Run with FIXTURE_HANG: the fixture waits for input whenever `arg` is among its arguments.
fn hangs_on(arg: &str) {
    let dir = scratch("hang");
    let config = dir.join("clerical.toml");
    // timing: the timeout is what these runs are about: a short one, which the hang always reaches
    std::fs::write(&config, fixture_config_with(1, "")).unwrap();
    let out = Command::new(CLERICAL)
        .args(["check", "--json", "--config"])
        .arg(&config)
        .arg("--")
        .arg(fixture())
        .env("FIXTURE_STATE", &dir)
        .env("FIXTURE_HANG", arg)
        .env_remove("FIXTURE_FAULT")
        .output()
        .unwrap();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    let failed: BTreeSet<String> = json["failures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["rule"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        failed,
        BTreeSet::from(["input.no-prompt".to_owned()]),
        "hang on {arg}: {json:#}"
    );
    let shown = json["failures"].to_string();
    assert!(
        shown.contains(arg) || arg == "bare",
        "hang on {arg}: the failure names the run: {json:#}"
    );
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn input_no_prompt_fails_on_a_timeout_in_the_bare_run() {
    hangs_on("bare");
}

#[test]
fn input_no_prompt_fails_on_a_timeout_in_the_unknown_flag_run() {
    hangs_on("--clerical-no-such-flag");
}

#[test]
fn input_no_prompt_fails_on_a_timeout_in_the_help_run() {
    hangs_on("--help");
}

#[test]
fn input_no_prompt_fails_on_a_timeout_in_the_json_run() {
    hangs_on("--json");
}

#[test]
fn input_no_prompt_fails_on_a_timeout_in_the_empty_list_run() {
    hangs_on("none");
}

#[test]
fn input_no_prompt_fails_on_a_timeout_in_the_fields_run() {
    hangs_on("--fields");
}

#[test]
fn input_no_prompt_fails_on_a_timeout_in_the_full_run() {
    hangs_on("--full");
}

#[test]
fn out_closed_pipe_names_the_help_run_and_shows_the_error() {
    let got = check(Some("closed-pipe-help"), "");
    let message = got.json["failures"][0]["message"].as_str().unwrap();
    assert!(message.contains("--help exited 0"), "{message}");
    assert!(message.contains("cannot write: Broken pipe"), "{message}");
}

/// Whether `out.closed-pipe` passes for a shell script, which clerical runs bare and with `--help`. `start` runs
/// clerical: nothing, or a command in front of it.
fn closed_pipe_passes(start: &[&str], script: &str) -> bool {
    let config = scratch("closed-pipe").join("clerical.toml");
    // timing: the hang ceiling; a passing run never waits that long
    std::fs::write(&config, "timeout = 60\n").unwrap();
    let config = config.display().to_string();
    let mut argv = start.to_vec();
    argv.extend([CLERICAL, "check", "--json", "--config", &config, "--"]);
    argv.extend(["sh", "-c", script]);
    let out = Command::new(argv[0]).args(&argv[1..]).output().unwrap();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    !json["failures"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["rule"] == "out.closed-pipe")
}

#[test]
fn out_closed_pipe_passes_every_quiet_stop() {
    for script in [
        // Stopped by SIGPIPE: the message after it is never printed.
        "echo data; echo late >&2",
        "trap '' PIPE; echo data 2>/dev/null; exit 0",
        "trap '' PIPE; echo data 2>/dev/null || exit 141",
        // The process ID differs in each run.
        "echo \"run $$ took $$ ms\" >&2; echo data",
        // Fails in its normal run too.
        "trap '' PIPE; echo data; exit 1",
    ] {
        assert!(closed_pipe_passes(&[], script), "{script}");
    }
}

#[test]
fn out_closed_pipe_fails_on_another_signal() {
    let script = "trap '' PIPE; echo data 2>/dev/null || kill -TERM $$";
    assert!(!closed_pipe_passes(&[], script));
}

/// A checked command gets the system's default for SIGPIPE, also when clerical was started with it ignored. In the
/// script, only the signal keeps the message from being printed: a shell can't undo a signal it was started to ignore.
#[test]
fn out_closed_pipe_gives_the_command_the_default_for_sigpipe() {
    let ignored = ["sh", "-c", "trap '' PIPE; exec \"$0\" \"$@\""];
    assert!(closed_pipe_passes(
        &ignored,
        "echo data 2>/dev/null; if [ $? != 0 ]; then echo late >&2; fi"
    ));
}
