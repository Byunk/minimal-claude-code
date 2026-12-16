use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use claude_code::Effort;
use serde::Deserialize;
use serde::de::DeserializeOwned;

/// A benchmark setup: `bench.toml` and the files in `cases/`.
pub(crate) struct Bench {
    pub(crate) dir: PathBuf,
    pub(crate) agent: Agent,
    pub(crate) cases: Vec<Case>,
    pub(crate) matrix: Matrix,
    pub(crate) limits: Limits,
    pub(crate) judge: Judge,
}

impl Bench {
    /// Loads the [`Bench`] from the given `dir`.
    pub(crate) fn load(dir: &Path) -> Result<Self> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct File {
            /// Relative to the directory of the benchmark.
            agent: PathBuf,
            matrix: Matrix,
            limits: Limits,
            judge: Judge,
        }

        let file: File = read_toml(&dir.join("bench.toml"))?;

        let mut cases = Vec::new();
        for entry in fs::read_dir(dir.join("cases")).context("the benchmark has no cases/")? {
            let path = entry?.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "toml")
            {
                cases.push(Case::load(&path)?);
            }
        }
        ensure!(!cases.is_empty(), "the benchmark has no cases");
        cases.sort_unstable_by(|a, b| a.name.cmp(&b.name));

        Ok(Self {
            dir: dir.to_owned(),
            agent: Agent::load(&dir.join(file.agent))?,
            cases,
            matrix: file.matrix,
            limits: file.limits,
            judge: file.judge,
        })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Matrix {
    pub(crate) models: Vec<String>,
    pub(crate) efforts: Vec<Effort>,
    pub(crate) repetitions: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Limits {
    /// The limit of one claude code call, so the judge has the same time again.
    timeout_seconds: u64,
}

impl Limits {
    /// Returns the timeout duration for a single claude code call.
    pub(crate) fn timeout(&self) -> Duration {
        Duration::from_secs(self.timeout_seconds)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Judge {
    pub(crate) model: String,
}

#[derive(Clone)]
pub(crate) struct Case {
    /// The name of the file.
    pub(crate) name: String,
    pub(crate) prompt: String,
    /// Facts that a person read in a source, so a reply can be graded against them.
    pub(crate) checklist: Vec<String>,
    pub(crate) version: u32,
}

impl Case {
    /// Loads a [`Case`] from the given `path`.
    fn load(path: &Path) -> Result<Self> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct File {
            version: u32,
            prompt: String,
            checklist: Vec<String>,
        }

        let File {
            version,
            prompt,
            checklist,
        } = read_toml(path)?;
        ensure!(
            !checklist.is_empty(),
            "{}: the checklist is empty",
            path.display()
        );
        Ok(Self {
            name: file_stem(path)?,
            version,
            prompt,
            checklist,
        })
    }
}

pub(crate) struct Agent {
    pub(crate) name: String,
    pub(crate) version: u32,
    pub(crate) content: String,
}

impl Agent {
    /// Loads an [`Agent`] from the given `path`.
    fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path).with_context(|| path.display().to_string())?;
        let name = frontmatter(&content)
            .find_map(|line| line.strip_prefix("name:"))
            .with_context(|| format!("{}: the agent has no name", path.display()))?;
        let version = frontmatter(&content)
            .skip_while(|line| *line != "metadata:")
            .skip(1)
            .take_while(|line| line.starts_with(' '))
            .find_map(|line| line.trim().strip_prefix("version:"))
            .with_context(|| format!("{}: the agent has no metadata.version", path.display()))?;
        let version = version
            .trim()
            .trim_matches('"')
            .parse()
            .with_context(|| format!("{}: metadata.version is not a number", path.display()))?;
        Ok(Self {
            name: name.trim().to_owned(),
            version,
            content,
        })
    }

    /// Returns the agent file without its `model` and `effort`.
    ///
    /// The [docs] do not tell if `--model` and `--effort` override the two fields. Without the
    /// fields, the options are the only source.
    ///
    /// [docs]: https://code.claude.com/docs/en/sub-agents
    pub(crate) fn without_setting(&self) -> String {
        let end = frontmatter(&self.content).count() + 1;
        let is_setting = |line: &str| line.starts_with("model:") || line.starts_with("effort:");
        self.content
            .lines()
            .enumerate()
            .filter(|(index, line)| *index >= end || !is_setting(line))
            .map(|(_, line)| format!("{line}\n"))
            .collect()
    }
}

/// Returns the lines between the two `---` lines.
fn frontmatter(content: &str) -> impl Iterator<Item = &str> {
    content.lines().skip(1).take_while(|line| *line != "---")
}

fn read_toml<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    toml::from_str(&text).with_context(|| path.display().to_string())
}

fn file_stem(path: &Path) -> Result<String> {
    let stem = path.file_stem().and_then(|stem| stem.to_str());
    Ok(stem
        .with_context(|| format!("{} is not UTF-8", path.display()))?
        .to_owned())
}
