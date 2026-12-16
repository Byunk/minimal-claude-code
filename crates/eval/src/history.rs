use std::fs;
use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};
use claude_code::{ContentBlock, Effort, Run};
use serde::{Deserialize, Serialize};

use crate::bench::{Agent, Case};
use crate::trial::Trial;

/// A history of benchmark runs.
pub(crate) struct History {
    path: PathBuf,
    pub(crate) records: Vec<Record>,
}

impl History {
    /// Loads the [`History`].
    pub(crate) fn load(path: PathBuf) -> Result<Self> {
        let records = if path.exists() {
            fs::read_to_string(&path)?
                .lines()
                .map(|line| serde_json::from_str(line).context("a history line is not valid"))
                .collect::<Result<_>>()?
        } else {
            Vec::new()
        };
        Ok(Self { path, records })
    }

    /// Appends a [`Record`] to the history.
    pub(crate) fn append(&mut self, record: Record) -> Result<()> {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{}", serde_json::to_string(&record)?)?;
        self.records.push(record);
        Ok(())
    }

    /// Returns true if the history has this repetition of the trial of the agent.
    pub(crate) fn contains(&self, agent: &Agent, trial: &Trial) -> bool {
        self.records.iter().any(|record| {
            record.agent_version == agent.version
                && record.is_of(&trial.case)
                && record.model == trial.model
                && record.effort == trial.effort
                && record.repetition == trial.repetition
        })
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Record {
    pub(crate) agent_version: u32,
    pub(crate) case: String,
    pub(crate) case_version: u32,
    pub(crate) model: String,
    pub(crate) effort: Effort,
    /// The old lines do not have it. They are all the first repetition.
    #[serde(default)]
    pub(crate) repetition: usize,
    pub(crate) claude_code: Option<String>,
    #[serde(flatten)]
    pub(crate) score: Score,
    #[serde(flatten)]
    pub(crate) metrics: Metrics,
}

impl Record {
    /// Returns true if the record is of the current version of the case.
    pub(crate) fn is_of(&self, case: &Case) -> bool {
        self.case == case.name && self.case_version == case.version
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct Score {
    pub(crate) covered: usize,
    pub(crate) missing: usize,
    pub(crate) wrong: usize,
}

impl Score {
    /// Returns the correctness score.
    pub(crate) fn correctness(self) -> f64 {
        self.covered as f64 / (self.covered + self.missing + self.wrong) as f64
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Metrics {
    pub(crate) input: u64,
    pub(crate) cache_write: u64,
    pub(crate) cache_read: u64,
    pub(crate) output: u64,
    pub(crate) cost_usd: f64,
    pub(crate) duration_ms: u64,
    pub(crate) tool_calls: usize,
}

impl Metrics {
    /// Sums the usage of all models in the run.
    pub(crate) fn from_run(run: &Run) -> Self {
        let usage = run.result.model_usage.values();
        Self {
            input: usage.clone().map(|u| u.input_tokens).sum(),
            cache_write: usage.clone().map(|u| u.cache_creation_input_tokens).sum(),
            cache_read: usage.clone().map(|u| u.cache_read_input_tokens).sum(),
            output: usage.map(|u| u.output_tokens).sum(),
            cost_usd: run.result.total_cost_usd,
            duration_ms: run.result.duration_ms,
            tool_calls: run
                .messages
                .iter()
                .flat_map(|message| &message.content)
                .filter(|block| matches!(block, ContentBlock::ToolUse { .. }))
                .count(),
        }
    }
}
