use std::{collections::HashSet, fs, path::PathBuf};

use anyhow::{ensure, Context};
use clap::{Parser, Subcommand};
use sdp_core::{collapse_hypotheses, CollapseResult, DescentRun, ScaleLevel};
use serde_json::{json, Value};

#[derive(Debug, Parser)]
#[command(name = "sdp")]
#[command(about = "Scale Descent Protocol inspector")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Inspect {
        file: PathBuf,
        /// Emit a versioned machine-readable causal report instead of text.
        #[arg(long)]
        json: bool,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Inspect { file, json } => inspect(file, json),
    }
}

fn inspect(file: PathBuf, json: bool) -> anyhow::Result<()> {
    let content =
        fs::read_to_string(&file).with_context(|| format!("failed to read {}", file.display()))?;
    let run: DescentRun = serde_json::from_str(&content)
        .with_context(|| format!("failed to parse {}", file.display()))?;

    let result = collapse_hypotheses(run.current_scale, &run.hypotheses)?;

    if json {
        let report = causal_report(&run, &result)?;
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    println!("Task: {}", run.task.task_id);
    println!("Goal: {}", run.task.goal);
    println!("Selected hypothesis: {}", result.selected_hypothesis_id);
    println!("Confidence: {:.2}", result.confidence);
    println!("Decision: {:?}", result.decision);
    println!("Reason: {}", result.reason);

    Ok(())
}

fn causal_report(run: &DescentRun, result: &CollapseResult) -> anyhow::Result<Value> {
    ensure!(
        matches!(
            run.task.required_scale,
            ScaleLevel::Micro | ScaleLevel::Pico
        ),
        "causal report requires a Micro or Pico target"
    );
    ensure!(!run.task.task_id.trim().is_empty(), "empty task ID");

    let mut hypothesis_ids = HashSet::new();
    for hypothesis in &run.hypotheses {
        ensure!(
            !hypothesis.id.trim().is_empty() && hypothesis_ids.insert(&hypothesis.id),
            "empty or duplicate hypothesis ID"
        );
    }

    let selected = run
        .hypotheses
        .iter()
        .find(|hypothesis| hypothesis.id == result.selected_hypothesis_id)
        .context("selected hypothesis not found")?;
    let mut evidence_ids = HashSet::new();
    let mut evidence = Vec::new();
    for item in &selected.evidence {
        ensure!(
            !item.evidence_id.trim().is_empty() && evidence_ids.insert(&item.evidence_id),
            "empty or duplicate selected evidence ID"
        );
        ensure!(!item.source.trim().is_empty(), "empty evidence source");
        ensure!(
            item.scale != ScaleLevel::Collapse,
            "Collapse is not an evidence scale in the Guardian report"
        );
        evidence.push(json!({
            "evidence_id": item.evidence_id,
            "source": item.source,
            "scale": item.scale,
        }));
    }

    Ok(json!({
        "schema_version": "0.1",
        "task_id": run.task.task_id,
        "required_scale": run.task.required_scale,
        "current_scale": run.current_scale,
        "selected_hypothesis_id": result.selected_hypothesis_id,
        "confidence": result.confidence,
        "decision": result.decision,
        "evidence": evidence,
    }))
}
