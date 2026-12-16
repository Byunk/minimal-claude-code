use std::ffi::OsString;
use std::path::PathBuf;
use std::str::FromStr;

use serde::de::IntoDeserializer;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The [CLI options].
///
/// [CLI options]: https://code.claude.com/docs/en/cli-reference
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub model: Option<String>,
    pub effort: Option<Effort>,
    pub system_prompt: Option<String>,
    pub append_system_prompt: Option<String>,
    pub tools: Option<Vec<String>>,
    pub allowed_tools: Vec<String>,
    pub disallowed_tools: Vec<String>,
    pub permission_mode: Option<PermissionMode>,
    pub session: Session,
    pub max_turns: Option<u32>,
    pub max_budget_usd: Option<f64>,
    pub json_schema: Option<Value>,
    pub current_dir: Option<PathBuf>,
    pub env: Vec<(OsString, OsString)>,
    pub extra_args: Vec<OsString>,
}

impl Options {
    /// Converts the [`Options`] to a vector of [`OsString`] arguments.
    pub(crate) fn to_args(&self) -> Vec<OsString> {
        let mut args: Vec<OsString> = Vec::new();

        let single = [
            ("--model", self.model.clone()),
            ("--effort", self.effort.map(|e| e.as_str().to_owned())),
            ("--system-prompt", self.system_prompt.clone()),
            ("--append-system-prompt", self.append_system_prompt.clone()),
            (
                "--permission-mode",
                self.permission_mode.map(|m| m.as_str().to_owned()),
            ),
            ("--max-turns", self.max_turns.map(|n| n.to_string())),
            (
                "--max-budget-usd",
                self.max_budget_usd.map(|usd| usd.to_string()),
            ),
            (
                "--json-schema",
                self.json_schema.as_ref().map(Value::to_string),
            ),
        ];
        for (flag, value) in single {
            if let Some(value) = value {
                args.extend([flag.into(), value.into()]);
            }
        }

        match &self.session {
            Session::New => {}
            Session::Continue => args.push("--continue".into()),
            Session::Resume(id) => args.extend(["--resume".into(), id.into()]),
        }

        // Push `flag` and `values` into `args`.
        let mut push_list = |flag: &str, values: &[String]| {
            if !values.is_empty() {
                args.push(flag.into());
                args.extend(values.iter().map(OsString::from));
            }
        };

        match self.tools.as_deref() {
            None => {}
            // The CLI uses an empty name for "no tools".
            Some([]) => push_list("--tools", &[String::new()]),
            Some(tools) => push_list("--tools", tools),
        }
        push_list("--allowedTools", &self.allowed_tools);
        push_list("--disallowedTools", &self.disallowed_tools);

        args.extend(self.extra_args.iter().cloned());
        args
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

impl Effort {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
        }
    }
}

impl FromStr for Effort {
    type Err = serde::de::value::Error;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::deserialize(name.into_deserializer())
    }
}

/// See [permission modes].
///
/// [permission modes]: https://code.claude.com/docs/en/permission-modes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionMode {
    AcceptEdits,
    Auto,
    BypassPermissions,
    DontAsk,
    Manual,
    Plan,
}

impl PermissionMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::AcceptEdits => "acceptEdits",
            Self::Auto => "auto",
            Self::BypassPermissions => "bypassPermissions",
            Self::DontAsk => "dontAsk",
            Self::Manual => "manual",
            Self::Plan => "plan",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Session {
    #[default]
    New,
    /// Continues the most recent conversation in the current directory.
    Continue,
    /// Continues the conversation that has this [`RunResult::session_id`].
    ///
    /// [`RunResult::session_id`]: crate::RunResult::session_id
    Resume(String),
}
