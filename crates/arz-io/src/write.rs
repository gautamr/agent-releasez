//! The writers of `arz write`: a model that drafts a note from the facts (SPEC §5, §6.3). The
//! binary checks every draft; a writer only drafts. Mode 3, the Anthropic Messages API, is here;
//! mode 2 (ARZ-12) implements the same trait.

use std::fmt;

use arz_core::{Code, Problem};
use serde_json::{Value, json};

use crate::env::EnvSnapshot;
use crate::process;

/// The model of mode 3 when neither `--model` nor the configuration names one (SPEC §5).
pub const DEFAULT_MODEL: &str = "claude-sonnet-5-5";

/// The only address a release build sends the key to.
const MESSAGES_URL: &str = "https://api.anthropic.com/v1/messages";

/// The Messages API version arz speaks.
const API_VERSION: &str = "2023-06-01";

/// The most a note may take; a note that needs more is cut, and refused.
const MAX_TOKENS: u32 = 8192;

/// Who said a turn of the conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// arz: the facts, or the rejected lines to fix.
    User,
    /// The writer: a draft.
    Assistant,
}

/// One turn of the conversation with a writer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    /// Who said it.
    pub role: Role,
    /// What was said.
    pub text: String,
}

/// Something that drafts a note: the system prompt and the turns so far in, the draft out.
pub trait Writer {
    /// The next draft.
    ///
    /// # Errors
    ///
    /// The writer cannot be reached or fails; the message never holds a credential.
    fn draft(&self, system: &str, turns: &[Turn]) -> Result<String, Problem>;
}

/// The key of the Messages API. Its value is never printed: `Debug` shows `[redacted]`, and it
/// has no `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    /// A key as read from the environment.
    pub(crate) const fn new(value: String) -> Self {
        Self(value)
    }

    /// Whether it looks like a key: letters, digits, `-` and `_` only. Anything else could
    /// change the request it is written into.
    fn is_plain(&self) -> bool {
        !self.0.is_empty()
            && self.0.len() <= 256
            && self
                .0
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ApiKey([redacted])")
    }
}

/// Whether `model` is a plain model id: at most 100 letters, digits, `.`, `-`, `_` and `:`.
#[must_use]
pub fn is_model_id(model: &str) -> bool {
    !model.is_empty()
        && model.len() <= 100
        && model
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-_:".contains(&byte))
}

/// Mode 3: the Anthropic Messages API, through curl.
#[derive(Debug)]
pub struct ApiEngine<'env> {
    env: &'env EnvSnapshot,
    key: ApiKey,
    model: String,
    url: String,
}

impl<'env> ApiEngine<'env> {
    /// The engine for `model`, with the key from `ANTHROPIC_API_KEY`. `url` replaces the API's
    /// address in tests; release builds never pass one.
    ///
    /// # Errors
    ///
    /// `credential-missing` when `ANTHROPIC_API_KEY` is unset, empty or not a key;
    /// `flag-invalid` for a model id or URL that is not plain.
    pub fn new(env: &'env EnvSnapshot, model: &str, url: Option<&str>) -> Result<Self, Problem> {
        if !is_model_id(model) {
            return Err(Problem::error(
                Code::FlagInvalid,
                "the model id may hold only letters, digits, '.', '-', '_' and ':', at most 100",
            ));
        }
        let url = url.unwrap_or(MESSAGES_URL);
        if url
            .bytes()
            .any(|byte| byte <= b' ' || byte == b'"' || byte == b'\\' || byte >= 0x7f)
        {
            return Err(Problem::error(
                Code::FlagInvalid,
                "the API URL is not plain",
            ));
        }
        let key = env
            .api_key()
            .filter(|key| key.is_plain())
            .cloned()
            .ok_or_else(|| {
                let why = if env.api_key().is_some() {
                    "ANTHROPIC_API_KEY holds characters an API key never has"
                } else {
                    "ANTHROPIC_API_KEY is not set"
                };
                Problem::error(
                    Code::CredentialMissing,
                    format!(
                        "{why}, so no note is written. Set it to an Anthropic API key (in a workflow, from a secret), or skip this step or run arz render instead, which needs no model"
                    ),
                )
            })?;
        Ok(Self {
            env,
            key,
            model: model.to_owned(),
            url: url.to_owned(),
        })
    }

    /// The request body: the model, the system prompt and the turns.
    fn body(&self, system: &str, turns: &[Turn]) -> String {
        let messages: Vec<Value> = turns
            .iter()
            .map(|turn| {
                let role = match turn.role {
                    Role::User => "user",
                    Role::Assistant => "assistant",
                };
                json!({ "role": role, "content": turn.text })
            })
            .collect();
        json!({
            "model": self.model,
            "max_tokens": MAX_TOKENS,
            "system": system,
            "messages": messages,
        })
        .to_string()
    }

    /// curl's configuration, read from its standard input so that the key is in no argument and
    /// no environment variable.
    fn curl_config(&self, body: &str) -> String {
        let protocol = if self.url.starts_with("https://") {
            "=https"
        } else {
            "=http"
        };
        [
            format!("url = {}", quoted(&self.url)),
            format!("proto = {}", quoted(protocol)),
            "request = \"POST\"".to_owned(),
            format!("header = {}", quoted(&format!("x-api-key: {}", self.key.0))),
            format!(
                "header = {}",
                quoted(&format!("anthropic-version: {API_VERSION}"))
            ),
            "header = \"content-type: application/json\"".to_owned(),
            format!("data-binary = {}", quoted(body)),
            "silent".to_owned(),
            "show-error".to_owned(),
            "connect-timeout = 30".to_owned(),
            "max-time = 300".to_owned(),
            "write-out = \"\\n%{http_code}\"".to_owned(),
        ]
        .map(|line| line + "\n")
        .concat()
    }

    /// `text` with every occurrence of the key replaced, for text from curl or the API.
    fn redacted(&self, text: &str) -> String {
        text.replace(&self.key.0, "[redacted]")
    }
}

impl ApiEngine<'_> {
    /// One request: the HTTP status curl printed and the answer's body.
    fn send(&self, config: &str) -> Result<(String, String), Problem> {
        // -q first: no ~/.curlrc. Nothing else is an argument.
        let args = ["-q", "--config", "-"];
        let finished = process::run(
            self.env,
            "curl",
            &args,
            self.env.working_dir(),
            Some(config.as_bytes()),
        )
        .map_err(|problem| {
            if problem.code == Code::ToolMissing {
                Problem::error(
                    Code::ToolMissing,
                    "curl is not on PATH; arz write --engine api sends its request through curl, which macOS and GitHub runners have",
                )
            } else {
                problem
            }
        })?;
        if !finished.success {
            return Err(Problem::error(
                Code::ToolFailed,
                format!(
                    "curl could not reach the Messages API (exit {}): {}",
                    finished
                        .code
                        .map_or_else(|| "by signal".to_owned(), |code| code.to_string()),
                    self.redacted(&arz_core::untrusted_text(finished.stderr.trim_ascii()))
                ),
            ));
        }
        let printed = String::from_utf8_lossy(&finished.stdout);
        let (answer, status) = printed.rsplit_once('\n').unwrap_or(("", &printed));
        Ok((status.trim().to_owned(), answer.to_owned()))
    }
}

/// The statuses after which the same request is sent again: a rate limit, an overloaded or
/// failing server. arz retries itself, because curl's own retry would print every body.
const TRANSIENT: [&str; 6] = ["429", "500", "502", "503", "504", "529"];

/// The waits before the second and third attempt.
const WAITS: [u64; 2] = [2, 8];

impl Writer for ApiEngine<'_> {
    fn draft(&self, system: &str, turns: &[Turn]) -> Result<String, Problem> {
        let config = self.curl_config(&self.body(system, turns));
        let mut answered = self.send(&config)?;
        for wait in WAITS {
            if !TRANSIENT.contains(&answered.0.as_str()) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_secs(wait));
            answered = self.send(&config)?;
        }
        let (status, answer) = answered;
        let parsed: Option<Value> = serde_json::from_str(&answer).ok();
        match status.as_str() {
            "200" => text_of(parsed.as_ref()).map_err(|cut| {
                Problem::error(
                    Code::ToolFailed,
                    match cut {
                        Cut::MaxTokens => format!(
                            "the model stopped at max_tokens ({MAX_TOKENS}) before the note ended, so it is not written"
                        ),
                        Cut::Unreadable => {
                            "the Messages API answered 200 with no text arz can read".to_owned()
                        }
                    },
                )
            }),
            other => Err(Problem::error(
                Code::ToolFailed,
                format!(
                    "the Messages API answered {}{}{}{}",
                    arz_core::untrusted_text(other.as_bytes()),
                    parsed
                        .as_ref()
                        .map_or_else(String::new, |value| self.redacted(&error_of(value))),
                    if other == "401" || other == "403" {
                        "; check that ANTHROPIC_API_KEY holds a valid key"
                    } else {
                        ""
                    },
                    if TRANSIENT.contains(&other) {
                        "; it still failed after two retries, so try again later"
                    } else {
                        ""
                    }
                ),
            )),
        }
    }
}

/// Why a 200 answer gave no note.
enum Cut {
    MaxTokens,
    Unreadable,
}

/// The text blocks of an answer, joined, when the model finished.
fn text_of(answer: Option<&Value>) -> Result<String, Cut> {
    let answer = answer.ok_or(Cut::Unreadable)?;
    if answer.get("stop_reason").and_then(Value::as_str) == Some("max_tokens") {
        return Err(Cut::MaxTokens);
    }
    let blocks = answer
        .get("content")
        .and_then(Value::as_array)
        .ok_or(Cut::Unreadable)?;
    let text: String = blocks
        .iter()
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .collect();
    if text.trim().is_empty() {
        Err(Cut::Unreadable)
    } else {
        Ok(text)
    }
}

/// The type and message of an API error, cleaned and cut short.
fn error_of(answer: &Value) -> String {
    let kind = answer
        .pointer("/error/type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let message = answer
        .pointer("/error/message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let message: String = arz_core::untrusted_text(message.as_bytes())
        .chars()
        .take(300)
        .collect();
    if kind.is_empty() && message.is_empty() {
        String::new()
    } else {
        format!(": {}: {message}", arz_core::untrusted_text(kind.as_bytes()))
    }
}

/// A curl configuration value in double quotes. Backslashes and double quotes are escaped and
/// line breaks written as escapes, so a value is always one line of the configuration.
fn quoted(value: &str) -> String {
    let escaped: String = value
        .chars()
        .flat_map(|character| match character {
            '\\' => vec!['\\', '\\'],
            '"' => vec!['\\', '"'],
            '\n' => vec!['\\', 'n'],
            '\r' => vec!['\\', 'r'],
            '\t' => vec!['\\', 't'],
            other => vec![other],
        })
        .collect();
    format!("\"{escaped}\"")
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{ApiEngine, ApiKey, Role, Turn, is_model_id, quoted};
    use crate::env::EnvSnapshot;

    fn engine(env: &EnvSnapshot) -> ApiEngine<'_> {
        ApiEngine::new(env, "claude-sonnet-5-5", None).unwrap()
    }

    #[test]
    fn the_key_never_prints() {
        let key = ApiKey::new("sk-ant-secret".to_owned());
        assert_eq!(format!("{key:?}"), "ApiKey([redacted])");
        let env = EnvSnapshot::at(PathBuf::from("/")).with_api_key("sk-ant-secret");
        assert!(!format!("{env:?}").contains("sk-ant-secret"));
        assert!(!format!("{:?}", engine(&env)).contains("sk-ant-secret"));
        assert_eq!(engine(&env).redacted("a sk-ant-secret b"), "a [redacted] b");
    }

    #[test]
    fn a_value_stays_on_one_line_of_the_curl_configuration() {
        assert_eq!(quoted("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
        let env = EnvSnapshot::at(PathBuf::from("/")).with_api_key("sk-ant-secret");
        let engine = engine(&env);
        let body = engine.body(
            "rules\n\"quoted\"",
            &[Turn {
                role: Role::User,
                text: "facts\nurl = \"https://example.test\"".to_owned(),
            }],
        );
        let config = engine.curl_config(&body);
        assert_eq!(
            config
                .lines()
                .filter(|line| line.starts_with("url = "))
                .count(),
            1
        );
        assert!(config.contains("url = \"https://api.anthropic.com/v1/messages\"\n"));
        assert!(config.contains("proto = \"=https\"\n"));
        assert_eq!(config.lines().count(), 12);
    }

    #[test]
    fn a_key_or_model_that_is_not_plain_is_refused() {
        for good in ["claude-sonnet-5-5", "claude-opus-5-5", "a.b_c:d"] {
            assert!(is_model_id(good), "{good}");
        }
        for bad in ["", "a b", "a\"", "a\n", &"x".repeat(101)] {
            assert!(!is_model_id(bad), "{bad:?}");
        }
        let env = EnvSnapshot::at(PathBuf::from("/")).with_api_key("sk\"\nurl = \"x");
        let refused = ApiEngine::new(&env, "claude-sonnet-5-5", None).unwrap_err();
        assert_eq!(refused.code, arz_core::Code::CredentialMissing);
        let none = EnvSnapshot::at(PathBuf::from("/"));
        assert_eq!(
            ApiEngine::new(&none, "claude-sonnet-5-5", None)
                .unwrap_err()
                .code,
            arz_core::Code::CredentialMissing
        );
    }
}
