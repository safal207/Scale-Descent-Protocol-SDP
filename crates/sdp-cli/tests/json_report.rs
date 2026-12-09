use std::{path::PathBuf, process::Command};

use serde_json::Value;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/simple_descent.json")
}

#[test]
fn json_report_contains_selected_evidence_and_scales() {
    let output = Command::new(env!("CARGO_BIN_EXE_sdp-cli"))
        .arg("inspect")
        .arg(fixture())
        .arg("--json")
        .output()
        .expect("run SDP CLI");

    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).expect("valid JSON");
    assert_eq!(report["schema_version"], "0.1");
    assert_eq!(report["task_id"], "demo-task-001");
    assert_eq!(report["required_scale"], "Pico");
    assert_eq!(report["current_scale"], "Pico");
    assert_eq!(report["selected_hypothesis_id"], "H3");
    assert_eq!(report["decision"], "Commit");
    assert_eq!(report["confidence"].as_f64(), Some(1.0));
    let evidence = report["evidence"].as_array().expect("evidence array");
    assert_eq!(evidence.len(), 2);
    assert_eq!(evidence[0]["evidence_id"], "E2");
    assert_eq!(evidence[0]["source"], "trace:event-003");
    assert_eq!(evidence[0]["scale"], "Pico");
    assert_eq!(evidence[1]["evidence_id"], "E3");
    assert_eq!(evidence[1]["scale"], "Micro");
    assert!(report.get("case_id").is_none());
    assert!(report.get("case_digest").is_none());
}

#[test]
fn default_text_output_is_preserved() {
    let output = Command::new(env!("CARGO_BIN_EXE_sdp-cli"))
        .arg("inspect")
        .arg(fixture())
        .output()
        .expect("run SDP CLI");

    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(text.contains("Task: demo-task-001"));
    assert!(text.contains("Selected hypothesis: H3"));
    assert!(text.contains("Decision: Commit"));
}

#[test]
fn invalid_file_returns_error_without_json_report() {
    let output = Command::new(env!("CARGO_BIN_EXE_sdp-cli"))
        .arg("inspect")
        .arg(fixture().with_file_name("nonexistent.json"))
        .arg("--json")
        .output()
        .expect("run SDP CLI");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}
