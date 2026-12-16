//! Measures the correctness, tokens, and time of a claude code agent.
//!
//! ```sh
//! cargo run -p eval -- benches/researcher         # prints the history, and is free
//! cargo run -p eval -- benches/researcher --run   # runs what is missing, and costs money
//! ```
//!
//! Each benchmark has its own directory:
//!
//! - `bench.toml` sets which agent to test, with which models and efforts.
//! - `cases/` has one file for each question, with the facts that a good answer must include.
//! - `history.jsonl` keeps the score of every run.
//! - `results/` keeps the raw output of claude code.
//!
//! The agent and each case have a `version` that you increase by hand. `--run` does not see an edit
//! that keeps the version.

mod bench;
mod history;
mod report;
mod trial;

use std::fs;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use claude_code::Effort;
use tokio::task::JoinSet;

use crate::bench::Bench;
use crate::history::History;
use crate::trial::{Trial, measure, missing_trials};

const DEFAULT_JOBS: NonZeroUsize = NonZeroUsize::new(15).unwrap();

#[derive(Parser)]
struct Args {
    /// The directory of the benchmark.
    bench: PathBuf,
    /// Start the runs that are not in the history. This costs money.
    #[arg(long)]
    run: bool,
    /// Use these models in place of the ones in `bench.toml`.
    #[arg(long = "model")]
    models: Vec<String>,
    /// Use these efforts in place of the ones in `bench.toml`.
    #[arg(long = "effort")]
    efforts: Vec<Effort>,
    /// The maximum number of runs at the same time.
    #[arg(short, long, default_value_t = DEFAULT_JOBS)]
    jobs: NonZeroUsize,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let mut bench = Bench::load(&args.bench)?;
    let mut history = History::load(args.bench.join("history.jsonl"))?;

    if !args.models.is_empty() {
        bench.matrix.models = args.models;
    }
    if !args.efforts.is_empty() {
        bench.matrix.efforts = args.efforts;
    }
    let bench = Arc::new(bench);

    if args.run {
        let trials = missing_trials(&bench, &history);
        run(trials, &bench, &mut history, args.jobs).await?;
    }
    report::report(&bench, &history);
    Ok(())
}

async fn run(
    trials: Vec<Trial>,
    bench: &Arc<Bench>,
    history: &mut History,
    jobs: NonZeroUsize,
) -> Result<()> {
    eprintln!("{} runs to do", trials.len());

    let agent = &bench.agent;
    let results = bench
        .dir
        .join("results")
        .join(format!("v{}", agent.version));
    fs::create_dir_all(&results)?;
    fs::write(results.join(format!("{}.md", agent.name)), &agent.content)?;

    let mut pending = trials.into_iter();
    let mut running = JoinSet::new();
    loop {
        while running.len() < jobs.get()
            && let Some(trial) = pending.next()
        {
            eprintln!("start   {}", trial.name());
            let (bench, results) = (Arc::clone(bench), results.clone());
            running.spawn(async move {
                let outcome = measure(&trial, &bench, &results).await;
                (trial.name(), outcome)
            });
        }

        let Some(done) = running.join_next().await else {
            break;
        };
        match done? {
            (name, Ok(record)) => {
                eprintln!("done    {name}: {:.0}%", record.score.correctness() * 100.0);
                history.append(record)?;
            }
            (name, Err(error)) => eprintln!("FAILED  {name}: {error:#}"),
        }
    }
    Ok(())
}
