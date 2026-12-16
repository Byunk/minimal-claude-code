//! Runs the claude code binary in Rust.

mod options;
mod run;

use std::io;
use std::path::PathBuf;
use std::process::{Output, Stdio};

use tokio::io::AsyncWriteExt;
use tokio::process::Command;

pub use options::{Effort, Options, PermissionMode, Session};
pub use run::{
    ContentBlock, Message, ModelUsage, ParseError, PermissionDenial, ResultSubtype, Run, RunResult,
    Usage,
};

/// The claude code version that the types of this crate agree with.
pub const CLAUDE_CODE_VERSION: &str = "2.1.348";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not run claude")]
    Io(#[from] io::Error),

    /// The output is kept, because the run can have a cost even if its output is not usable.
    #[error("claude code stopped with {}: {}", output.status, String::from_utf8_lossy(&output.stderr).trim())]
    Parse { source: ParseError, output: Output },
}

/// A claude code binary.
#[derive(Clone, Debug)]
pub struct ClaudeCode {
    program: PathBuf,
}

impl Default for ClaudeCode {
    /// Creates a [`ClaudeCode`] with the claude code binary in `PATH`.
    fn default() -> Self {
        Self::with_program("claude")
    }
}

impl ClaudeCode {
    /// Creates a [`ClaudeCode`] with the given program.
    pub fn with_program(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
        }
    }

    /// Sends one prompt in [print mode], and waits until claude code exits.
    ///
    /// Claude code reports a failure inside the run, such as a reached budget, as a result. Such a
    /// run has a cost and messages, so it is `Ok`. Examine [`RunResult::is_error`].
    ///
    /// There is no time limit. If you drop the future, claude code is killed, so you can use
    /// `tokio::time::timeout` to set one.
    ///
    /// # Errors
    ///
    /// Please see [`Error`] for details.
    ///
    /// [print mode]: https://code.claude.com/docs/en/headless
    pub async fn run(&self, options: &Options, prompt: &str) -> Result<Run, Error> {
        let mut command = Command::new(&self.program);

        // The print mode accepts `stream-json` only together with `--verbose`.
        command
            .args(["--print", "--output-format", "stream-json", "--verbose"])
            .args(options.to_args())
            .envs(options.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        if let Some(dir) = &options.current_dir {
            command.current_dir(dir);
        }

        let mut child = command.spawn()?;
        let mut stdin = child.stdin.take().expect("stdin should be piped");

        let write_prompt = async move {
            match stdin.write_all(prompt.as_bytes()).await {
                // The claude code exits before it reads stdin if an option is incorrect.
                // The cause is then in stderr, so continue and read it.
                Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
                written => written,
            }
        };

        let ((), output) = tokio::try_join!(write_prompt, child.wait_with_output())?;
        String::from_utf8_lossy(&output.stdout)
            .parse()
            .map_err(|source| Error::Parse { source, output })
    }
}
