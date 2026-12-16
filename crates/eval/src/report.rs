use std::collections::{BTreeMap, BTreeSet};

use crate::bench::Bench;
use crate::history::{History, Record};

/// Prints a human-readable report of the benchmark run.
pub(crate) fn report(bench: &Bench, history: &History) {
    let (shown, ignored): (Vec<&Record>, Vec<&Record>) = history
        .records
        .iter()
        .partition(|record| bench.cases.iter().any(|case| record.is_of(case)));

    let versions: BTreeSet<u32> = shown.iter().map(|record| record.agent_version).collect();
    for version in versions {
        println!("## {} v{version}\n", bench.agent.name);
        let records = shown.iter().filter(|r| r.agent_version == version);
        print_table(bench, records.copied());
        println!();
    }
    if !ignored.is_empty() {
        println!(
            "{} old runs are not shown, because their case has a new version.",
            ignored.len()
        );
    }
}

fn print_table<'a>(bench: &Bench, records: impl Iterator<Item = &'a Record>) {
    let mut rows: BTreeMap<_, Vec<&Record>> = BTreeMap::new();
    for record in records {
        rows.entry((&record.model, record.effort))
            .or_default()
            .push(record);
    }

    print!("| model | effort | runs | correct |");
    for case in &bench.cases {
        print!(" {} |", case.name);
    }
    println!(" wrong | cost | time |");
    println!("|---|---|{}", "--:|".repeat(5 + bench.cases.len()));

    for ((model, effort), records) in rows {
        let by_case: Vec<Vec<&Record>> = bench
            .cases
            .iter()
            .map(|case| {
                let of_case = records.iter().filter(|r| r.is_of(case));
                of_case.copied().collect()
            })
            .collect();

        let mean = |value: &dyn Fn(&Record) -> f64| {
            let means = by_case.iter().filter(|r| !r.is_empty());
            average(means.map(|records| average(records.iter().map(|r| value(r)))))
        };

        print!(
            "| {} | {} | {} | {:.0}% |",
            model.trim_start_matches("claude-"),
            effort.as_str(),
            records.len(),
            mean(&|r| r.score.correctness()) * 100.0,
        );
        for records in &by_case {
            if records.is_empty() {
                print!(" - |");
            } else {
                let correctness = average(records.iter().map(|r| r.score.correctness()));
                print!(" {:.0}% |", correctness * 100.0);
            }
        }
        println!(
            " {:.1} | ${:.2} | {:.0}s |",
            mean(&|r| r.score.wrong as f64),
            mean(&|r| r.metrics.cost_usd),
            mean(&|r| r.metrics.duration_ms as f64 / 1e3),
        );
    }
}

fn average(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = values.fold((0.0, 0), |(sum, count), value| (sum + value, count + 1));
    sum / f64::from(count)
}
