//! clerical's own CLI: it passes its own checks, and its errors and exit codes follow ADR 0008.

use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

const CLERICAL: &str = env!("CARGO_BIN_EXE_clerical");

fn clerical(args: &[&str]) -> Output {
    Command::new(CLERICAL).args(args).output().unwrap()
}

fn json(out: &Output) -> Value {
    let stdout = String::from_utf8_lossy(&out.stdout);
    serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("invalid JSON ({e}):\n{stdout}"))
}

fn scratch_file(name: &str, text: &str) -> String {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.display().to_string()
}

#[test]
fn clerical_passes_its_own_checks() {
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("clerical.toml");
    let out = clerical(&[
        "check",
        "--json",
        "--config",
        config.to_str().unwrap(),
        "--",
        CLERICAL,
    ]);
    let report = json(&out);
    assert_eq!(
        report["total"], 0,
        "clerical fails its own checks: {report:#}"
    );
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn an_unknown_flag_is_a_structured_usage_error() {
    let out = clerical(&["rules", "--nope", "--json"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("--nope")
    );
    assert_eq!(String::from_utf8_lossy(&out.stderr).lines().count(), 1);
}

#[test]
fn an_unknown_field_is_a_usage_error() {
    let out = clerical(&["rules", "--fields", "id,colour", "--json"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("colour")
    );
}

#[test]
fn a_rule_turned_off_without_a_reason_is_a_config_error() {
    let config = scratch_file("no-reason.toml", "[off]\n\"help.example\" = \"\"\n");
    let out = clerical(&["check", "--json", "--config", &config, "--", CLERICAL]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("needs a reason")
    );
}

#[test]
fn turning_off_an_unknown_rule_is_a_config_error() {
    let config = scratch_file(
        "unknown-rule.toml",
        "[off]\n\"no.such-rule\" = \"because\"\n",
    );
    let out = clerical(&["check", "--json", "--config", &config, "--", CLERICAL]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no rule named no.such-rule")
    );
}

#[test]
fn a_command_that_does_not_exist_is_an_error() {
    let config = scratch_file("empty.toml", "");
    let out = clerical(&[
        "check",
        "--json",
        "--config",
        &config,
        "--",
        "/no/such/command",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("cannot run /no/such/command")
    );
}

#[test]
fn failures_are_a_structured_error_with_a_list() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fixture-cli");
    // timing: the hang ceiling; a passing run never waits that long
    let config = scratch_file("fixture.toml", "timeout = 60\n");
    let out = Command::new(CLERICAL)
        .args(["check", "--config", &config, "--"])
        .arg(&fixture)
        .env("FIXTURE_FAULT", "no-example")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    // Without a terminal and without --json: TOON with the failures, an error and a next step.
    let stdout = String::from_utf8_lossy(&out.stdout);
    let toon: Value = toon_format::decode_strict(stdout.trim_end()).unwrap();
    assert_eq!(toon["failures"][0]["rule"], "help.example");
    assert_eq!(toon["error"]["message"], "1 failure");
    assert!(
        toon["next"][0]
            .as_str()
            .unwrap()
            .starts_with("clerical rules help.example")
    );
    assert_eq!(String::from_utf8_lossy(&out.stderr).lines().count(), 1);
}

/// Run clerical with stdout, stderr or both going into a pipe whose reader has left: the exit code, and stderr if open.
fn clerical_unread(args: &[&str], close_stdout: bool, close_stderr: bool) -> (Option<i32>, String) {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut cmd = Command::new(CLERICAL);
    cmd.args(args).env("FIXTURE_FAULT", "no-example");
    if close_stdout {
        cmd.stdout(writer.try_clone().unwrap());
    }
    if close_stderr {
        cmd.stderr(writer);
    }
    let out = cmd.output().unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_closed_pipe_changes_neither_the_exit_code_nor_stderr() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("clerical.toml");
    let own = own.to_str().unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fixture-cli");
    let fixture = fixture.to_str().unwrap();
    // timing: the hang ceiling; a passing run never waits that long
    let config = scratch_file("closed-pipe.toml", "timeout = 60\n");
    for (args, code) in [
        (&[][..], 0),
        (&["--help"], 0),
        (&["--version"], 0),
        (&["rules"], 0),
        (&["rules", "--json"], 0),
        (&["--no-such-flag"], 2),
        (&["check", "--config", "/no/such/file", "--", CLERICAL], 1),
        (&["check", "--config", own, "--", CLERICAL], 0),
        (&["check", "--config", &config, "--", fixture], 1),
    ] {
        // A failure says so in one line, as it does when stdout is read.
        let lines = usize::from(code != 0);
        for (close_stdout, close_stderr) in [(true, false), (false, true), (true, true)] {
            let (got, stderr) = clerical_unread(args, close_stdout, close_stderr);
            let run = format!("{args:?}, closed: stdout {close_stdout}, stderr {close_stderr}");
            assert_eq!(got, Some(code), "{run}: {stderr}");
            if !close_stderr {
                assert_eq!(stderr.lines().count(), lines, "{run}: {stderr}");
            }
        }
    }
}

#[test]
fn output_lost_to_a_full_disk_is_an_error() {
    let full = std::fs::File::create("/dev/full").unwrap();
    let out = Command::new(CLERICAL)
        .arg("rules")
        .stdout(full)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("No space left"), "{stderr}");
}

#[test]
fn an_absurd_timeout_is_a_config_error() {
    let config = scratch_file("timeout.toml", "timeout = 100000\n");
    let out = clerical(&["check", "--json", "--config", &config, "--", CLERICAL]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        json(&out)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("timeout")
    );
}

#[test]
fn a_usage_error_keeps_all_of_clap_s_message() {
    let out = clerical(&["check", "--json"]);
    assert_eq!(out.status.code(), Some(2));
    let error = &json(&out)["error"];
    assert!(
        error["message"].as_str().unwrap().contains("required"),
        "{error:#}"
    );
    assert!(
        error["detail"].as_str().unwrap().contains("Usage:"),
        "{error:#}"
    );
    assert_eq!(String::from_utf8_lossy(&out.stderr).lines().count(), 1);
}
