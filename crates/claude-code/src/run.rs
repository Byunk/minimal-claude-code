use std::collections::BTreeMap;
use std::str::FromStr;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// The [`stream-json`] output of one run.
///
/// Parse [`Self::raw`] to read a saved run again.
///
/// [`stream-json`]: https://code.claude.com/docs/en/headless
#[derive(Clone, Debug)]
pub struct Run {
    /// All the JSON lines.
    pub raw: String,
    /// The version that ran. It can be different from [`CLAUDE_CODE_VERSION`].
    ///
    /// [`CLAUDE_CODE_VERSION`]: crate::CLAUDE_CODE_VERSION
    pub version: Option<String>,
    pub messages: Vec<Message>,
    pub result: RunResult,
}

impl FromStr for Run {
    type Err = ParseError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let mut version = None;
        let mut messages: Vec<Message> = Vec::new();
        let mut result = None;

        for line in raw.lines() {
            match serde_json::from_str(line)? {
                Event::System {
                    claude_code_version: Some(current),
                } => version = Some(current),
                Event::Assistant {
                    parent_tool_use_id,
                    message,
                } => match messages.iter_mut().find(|m| m.id == message.id) {
                    Some(known) => known.content.extend(message.content),
                    None => messages.push(Message {
                        id: message.id,
                        parent_tool_use_id,
                        usage: message.usage,
                        content: message.content,
                    }),
                },
                // Background work can start another turn, and each turn prints a result.
                // In this case, we keep the last result that has the totals.
                Event::Result(last) => result = Some(last),
                Event::System { .. } | Event::Other => {}
            }
        }

        Ok(Self {
            raw: raw.to_owned(),
            version,
            messages,
            result: result.ok_or(ParseError::NoResult)?,
        })
    }
}

/// One response of the model.
///
/// Claude code prints one event for each content block, and repeats the same id and usage in each
/// event. These events are one message here, so that the sum of the usage is [correct].
///
/// [correct]: https://code.claude.com/docs/en/agent-sdk/cost-tracking
#[derive(Clone, Debug)]
pub struct Message {
    pub id: String,
    /// The tool call that started the subagent, if any.
    pub parent_tool_use_id: Option<String>,
    /// `output_tokens` is [only a placeholder] here. Read it from [`RunResult::usage`].
    ///
    /// [only a placeholder]: https://code.claude.com/docs/en/agent-sdk/cost-tracking#read-output-tokens-from-the-result-message
    pub usage: Usage,
    pub content: Vec<ContentBlock>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
    Text {
        text: String,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    #[serde(other)]
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Usage {
    /// The input tokens that are not in the two cache counts.
    pub input_tokens: u64,
    #[serde(deserialize_with = "null_as_zero")]
    pub cache_creation_input_tokens: u64,
    #[serde(deserialize_with = "null_as_zero")]
    pub cache_read_input_tokens: u64,
    pub output_tokens: u64,
}

/// The API can return `null` for the [cache counts].
///
/// [cache counts]: https://code.claude.com/docs/en/agent-sdk/typescript#usage
fn null_as_zero<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Clone, Debug, Deserialize)]
pub struct RunResult {
    /// It is also [`Success`] when the API refuses the request, for example because of an invalid
    /// key. Use [`Self::is_error`] to find a failure.
    ///
    /// [`Success`]: ResultSubtype::Success
    pub subtype: ResultSubtype,
    pub is_error: bool,
    /// The HTTP status of the API error that stopped the run.
    pub api_error_status: Option<u16>,
    /// The last response, or the message of the API error. Only [`ResultSubtype::Success`] has it.
    #[serde(rename = "result")]
    pub text: Option<String>,
    /// The output that agrees with [`Options::json_schema`].
    ///
    /// [`Options::json_schema`]: crate::Options::json_schema
    pub structured_output: Option<Value>,
    /// The causes of the stop, if the subtype is not [`ResultSubtype::Success`].
    #[serde(default)]
    pub errors: Vec<String>,
    #[serde(default)]
    pub permission_denials: Vec<PermissionDenial>,
    pub session_id: String,
    pub num_turns: u32,
    pub duration_ms: u64,
    /// An [estimate] that includes the subagents. If the run resumed a session, it also includes
    /// the earlier runs of that session.
    ///
    /// [estimate]: https://code.claude.com/docs/en/agent-sdk/cost-tracking
    pub total_cost_usd: f64,
    /// The usage of the main conversation, without the subagents.
    pub usage: Usage,
    /// The usage of each model. It includes the same calls as
    /// [`Self::total_cost_usd`].
    #[serde(rename = "modelUsage", default)]
    pub model_usage: BTreeMap<String, ModelUsage>,
}

/// The [cause of the stop].
///
/// [cause of the stop]: https://code.claude.com/docs/en/agent-sdk/agent-loop#handle-the-result
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultSubtype {
    Success,
    ErrorDuringExecution,
    ErrorMaxBudgetUsd,
    ErrorMaxStructuredOutputRetries,
    ErrorMaxTurns,
    /// A subtype that this crate does not know. Read it from [`Run::raw`].
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PermissionDenial {
    pub tool_name: String,
    pub tool_use_id: String,
    pub tool_input: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelUsage {
    /// The input tokens that are not in the two cache counts.
    pub input_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub cache_read_input_tokens: u64,
    pub output_tokens: u64,
    #[serde(rename = "costUSD")]
    pub cost_usd: f64,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("an event is not valid")]
    Json(#[from] serde_json::Error),
    #[error("there is no result event")]
    NoResult,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Event {
    System {
        // claude: only the `init` event has it.
        claude_code_version: Option<String>,
    },
    Assistant {
        parent_tool_use_id: Option<String>,
        message: AssistantMessage,
    },
    Result(RunResult),
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct AssistantMessage {
    id: String,
    usage: Usage,
    content: Vec<ContentBlock>,
}
