//! Safe, deterministic context snapshots for one-shot Agent runs.
//!
//! A packet contains only user-visible conversation text and references the
//! caller selected explicitly. Hidden reasoning, system prompts, and raw tool
//! traffic are counted in the receipt but never serialized into the packet.

use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::sync::LazyLock;
use thiserror::Error;
use wisp_llm::{Message, Role};

pub const CONTEXT_PACKET_VERSION: u32 = 1;
pub const DEFAULT_CONTEXT_PACKET_MAX_CHARS: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextPacketStatus {
    Complete,
    Degraded,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextPacketRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextPacketScope {
    QuestionOnly,
    #[serde(rename = "recent_visible_8", alias = "recent_visible8")]
    RecentVisible8,
    #[default]
    FullVisible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextPacketMessage {
    pub sequence: i64,
    pub role: ContextPacketRole,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextPacketReference {
    pub id: String,
    pub kind: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextExclusionCounts {
    pub system_messages: usize,
    pub hidden_reasoning_fields: usize,
    pub raw_tool_calls: usize,
    pub raw_tool_messages: usize,
    pub secret_fragments: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextPacket {
    pub version: u32,
    #[serde(default)]
    pub scope: ContextPacketScope,
    pub current_question: String,
    pub messages: Vec<ContextPacketMessage>,
    pub references: Vec<ContextPacketReference>,
    pub char_count: usize,
    pub estimated_tokens: usize,
    pub content_hash: String,
    pub status: ContextPacketStatus,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextReceipt {
    pub version: u32,
    #[serde(default)]
    pub scope: ContextPacketScope,
    pub included_message_sequences: Vec<i64>,
    pub included_reference_ids: Vec<String>,
    pub artifact_ids: Vec<String>,
    pub prior_result_attempt_ids: Vec<String>,
    pub excluded: ContextExclusionCounts,
    pub char_count: usize,
    pub estimated_tokens: usize,
    pub max_chars: usize,
    pub content_hash: String,
    pub status: ContextPacketStatus,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuiltContextPacket {
    pub packet: ContextPacket,
    pub receipt: ContextReceipt,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ContextPacketError {
    #[error("current question is required")]
    MissingQuestion,
    #[error("context packet max_chars must be positive")]
    InvalidBudget,
    #[error("context reference id, kind, and label are required")]
    InvalidReference,
    #[error("duplicate context reference id: {0}")]
    DuplicateReference(String),
    #[error("context packet serialization failed: {0}")]
    Serialization(String),
}

#[derive(Serialize)]
struct HashInput<'a> {
    version: u32,
    scope: ContextPacketScope,
    current_question: &'a str,
    messages: &'a [ContextPacketMessage],
    references: &'a [ContextPacketReference],
}

static BEARER_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)(authorization\s*:\s*bearer\s+)(?:"(?:\\.|[^"\\\r\n])*"|'(?:\\.|[^'\\\r\n])*'|[^\s,;]+)"#,
    )
        .expect("static bearer secret regex")
});
static NAMED_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)((?:"(?:\\.|[^"\\\r\n])*(?:api[_ -]?key|token|password|secret)(?:\\.|[^"\\\r\n])*"|'(?:\\.|[^'\\\r\n])*(?:api[_ -]?key|token|password|secret)(?:\\.|[^'\\\r\n])*'|\b(?:[A-Za-z0-9.-]+_)+(?:token|key|secret)\b|\b[A-Za-z0-9_.-]*(?:api[_-]?key|token|password|secret)[A-Za-z0-9_.-]*\b)\s*[:=]\s*)(?:"(?:\\.|[^"\\\r\n])*"|'(?:\\.|[^'\\\r\n])*'|[^\s,;<>}\]]+)"#,
    )
    .expect("static named secret regex")
});
static PRIVATE_KEY_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----")
        .expect("static private key secret regex")
});
static PREFIXED_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:sk-[A-Za-z0-9_-]{8,}|gh[pousr]_[A-Za-z0-9_]{8,})\b")
        .expect("static prefixed secret regex")
});

/// Build one immutable packet without truncation or summarization.
///
/// `references` must already be selected by the user or resolved by the host
/// from user-selected IDs. Merely existing Artifacts or Agent results are never
/// discovered or added here.
pub fn build_context_packet(
    question: &str,
    messages: &[(i64, Message)],
    references: Vec<ContextPacketReference>,
    max_chars: usize,
) -> Result<BuiltContextPacket, ContextPacketError> {
    build_context_packet_for_scope(
        question,
        messages,
        references,
        ContextPacketScope::FullVisible,
        max_chars,
    )
}

pub fn build_context_packet_for_scope(
    question: &str,
    messages: &[(i64, Message)],
    references: Vec<ContextPacketReference>,
    scope: ContextPacketScope,
    max_chars: usize,
) -> Result<BuiltContextPacket, ContextPacketError> {
    if question.trim().is_empty() {
        return Err(ContextPacketError::MissingQuestion);
    }
    if max_chars == 0 {
        return Err(ContextPacketError::InvalidBudget);
    }
    validate_references(&references)?;

    let mut excluded = ContextExclusionCounts::default();
    let current_question = redact_secrets(question.trim(), &mut excluded.secret_fragments);
    let mut visible_messages = Vec::new();
    for (sequence, message) in messages {
        if message
            .reasoning
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        {
            excluded.hidden_reasoning_fields += 1;
        }
        excluded.raw_tool_calls += message.tool_calls.len();
        let role = match message.role {
            Role::System => {
                excluded.system_messages += 1;
                continue;
            }
            Role::User => ContextPacketRole::User,
            Role::Assistant => ContextPacketRole::Assistant,
            Role::Tool if message.tool_name.as_deref() == Some("attempt_completion") => {
                ContextPacketRole::Assistant
            }
            Role::Tool => {
                excluded.raw_tool_messages += 1;
                continue;
            }
        };
        let content = message.content.as_text();
        if content.trim().is_empty() {
            continue;
        }
        visible_messages.push(ContextPacketMessage {
            sequence: *sequence,
            role,
            content: content.trim().to_string(),
        });
    }

    match scope {
        ContextPacketScope::QuestionOnly => visible_messages.clear(),
        ContextPacketScope::RecentVisible8 => {
            let keep_from = visible_messages.len().saturating_sub(8);
            visible_messages.drain(..keep_from);
        }
        ContextPacketScope::FullVisible => {}
    }
    for message in &mut visible_messages {
        message.content = redact_secrets(&message.content, &mut excluded.secret_fragments);
    }

    let references = references
        .into_iter()
        .map(|mut reference| {
            reference.label =
                redact_secrets(reference.label.trim(), &mut excluded.secret_fragments);
            reference.content = reference
                .content
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| redact_secrets(value, &mut excluded.secret_fragments));
            reference
        })
        .collect::<Vec<_>>();
    let hash_input = HashInput {
        version: CONTEXT_PACKET_VERSION,
        scope,
        current_question: &current_question,
        messages: &visible_messages,
        references: &references,
    };
    let serialized = serde_json::to_vec(&hash_input)
        .map_err(|error| ContextPacketError::Serialization(error.to_string()))?;
    let char_count = String::from_utf8_lossy(&serialized).chars().count();
    let estimated_tokens = char_count.saturating_add(3) / 4;
    let content_hash = format!("sha256:{}", hex_digest(Sha256::digest(&serialized)));

    let mut reasons = Vec::new();
    let status = if char_count > max_chars {
        reasons.push(format!(
            "Context contains {char_count} characters, exceeding the {max_chars}-character limit. Narrow the visible conversation or selected references and try again."
        ));
        ContextPacketStatus::Blocked
    } else if excluded.secret_fragments > 0 {
        reasons.push(format!(
            "{} credential-like fragment(s) were redacted before delegation.",
            excluded.secret_fragments
        ));
        ContextPacketStatus::Degraded
    } else {
        ContextPacketStatus::Complete
    };
    let included_message_sequences = visible_messages
        .iter()
        .map(|message| message.sequence)
        .collect();
    let included_reference_ids = references
        .iter()
        .map(|reference| reference.id.clone())
        .collect();
    let artifact_ids = references
        .iter()
        .filter(|reference| reference.kind == "artifact")
        .map(|reference| reference.id.clone())
        .collect();
    let prior_result_attempt_ids = references
        .iter()
        .filter(|reference| reference.kind == "agent_result")
        .map(|reference| reference.id.clone())
        .collect();

    Ok(BuiltContextPacket {
        packet: ContextPacket {
            version: CONTEXT_PACKET_VERSION,
            scope,
            current_question,
            messages: visible_messages,
            references,
            char_count,
            estimated_tokens,
            content_hash: content_hash.clone(),
            status,
            reasons: reasons.clone(),
        },
        receipt: ContextReceipt {
            version: CONTEXT_PACKET_VERSION,
            scope,
            included_message_sequences,
            included_reference_ids,
            artifact_ids,
            prior_result_attempt_ids,
            excluded,
            char_count,
            estimated_tokens,
            max_chars,
            content_hash,
            status,
            reasons,
        },
    })
}

fn validate_references(references: &[ContextPacketReference]) -> Result<(), ContextPacketError> {
    let mut ids = HashSet::new();
    for reference in references {
        if reference.id.trim().is_empty()
            || reference.kind.trim().is_empty()
            || reference.label.trim().is_empty()
        {
            return Err(ContextPacketError::InvalidReference);
        }
        if !ids.insert(reference.id.as_str()) {
            return Err(ContextPacketError::DuplicateReference(reference.id.clone()));
        }
    }
    Ok(())
}

fn redact_secrets(value: &str, count: &mut usize) -> String {
    let mut redacted = value.to_string();
    *count = count.saturating_add(PRIVATE_KEY_SECRET.find_iter(&redacted).count());
    redacted = PRIVATE_KEY_SECRET
        .replace_all(&redacted, "[REDACTED PRIVATE KEY]")
        .into_owned();
    for (pattern, replacement) in [
        (&*BEARER_SECRET, "${1}[REDACTED]"),
        (&*NAMED_SECRET, "${1}[REDACTED]"),
        (&*PREFIXED_SECRET, "[REDACTED]"),
    ] {
        *count = count.saturating_add(pattern.find_iter(&redacted).count());
        redacted = pattern.replace_all(&redacted, replacement).into_owned();
    }
    redacted
}

fn hex_digest(bytes: impl AsRef<[u8]>) -> String {
    let bytes = bytes.as_ref();
    let mut value = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write;
        let _ = write!(value, "{byte:02x}");
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use wisp_llm::{FunctionCall, ToolCall};

    fn tool_call(id: &str, arguments: &str) -> ToolCall {
        ToolCall {
            id: id.into(),
            kind: "function".into(),
            function: FunctionCall {
                name: "read".into(),
                arguments: arguments.into(),
            },
        }
    }

    #[test]
    fn context_packet_excludes_hidden_and_raw_tool_content() {
        let mut assistant = Message::assistant("Visible assistant answer");
        assistant.reasoning = Some("HIDDEN_CHAIN".into());
        assistant.tool_calls = vec![tool_call("call-1", r#"{"path":"PRIVATE_ARGUMENT"}"#)];
        let messages = vec![
            (1, Message::system("SYSTEM_ONLY")),
            (2, Message::user("api_key=super-secret-value")),
            (3, assistant),
            (4, Message::tool("call-1", "read", "PRIVATE_TOOL_OUTPUT")),
            (
                5,
                Message::tool("done", "attempt_completion", "Visible final answer"),
            ),
        ];

        let built = build_context_packet("What changed?", &messages, vec![], 10_000).unwrap();
        let json = serde_json::to_string(&built.packet).unwrap();

        assert!(!json.contains("SYSTEM_ONLY"));
        assert!(!json.contains("HIDDEN_CHAIN"));
        assert!(!json.contains("PRIVATE_ARGUMENT"));
        assert!(!json.contains("PRIVATE_TOOL_OUTPUT"));
        assert!(!json.contains("super-secret-value"));
        assert!(json.contains("[REDACTED]"));
        assert!(json.contains("Visible assistant answer"));
        assert!(json.contains("Visible final answer"));
        assert_eq!(built.receipt.included_message_sequences, vec![2, 3, 5]);
        assert_eq!(built.receipt.excluded.system_messages, 1);
        assert_eq!(built.receipt.excluded.hidden_reasoning_fields, 1);
        assert_eq!(built.receipt.excluded.raw_tool_calls, 1);
        assert_eq!(built.receipt.excluded.raw_tool_messages, 1);
        assert_eq!(built.receipt.status, ContextPacketStatus::Degraded);
    }

    #[test]
    fn current_question_is_serialized_exactly_once() {
        let marker = "QUESTION_MARKER_741";
        let built = build_context_packet(
            marker,
            &[(1, Message::assistant("context"))],
            vec![],
            10_000,
        )
        .unwrap();
        let json = serde_json::to_string(&built.packet).unwrap();

        assert_eq!(json.matches(marker).count(), 1);
    }

    #[test]
    fn oversized_packet_is_blocked_without_truncation() {
        let tail = "DO_NOT_TRUNCATE_TAIL";
        let content = format!("{}{}", "x".repeat(300), tail);
        let built =
            build_context_packet("question", &[(1, Message::user(content))], vec![], 100).unwrap();

        assert_eq!(built.packet.status, ContextPacketStatus::Blocked);
        assert!(built.packet.messages[0].content.ends_with(tail));
        assert!(built.packet.char_count > built.receipt.max_chars);
        assert!(!built.packet.reasons.is_empty());
    }

    #[test]
    fn only_explicit_references_enter_the_packet_and_receipt() {
        let empty = build_context_packet("question", &[], vec![], 10_000).unwrap();
        assert!(empty.packet.references.is_empty());
        assert!(empty.receipt.prior_result_attempt_ids.is_empty());

        let selected = build_context_packet(
            "question",
            &[],
            vec![
                ContextPacketReference {
                    id: "artifact-1".into(),
                    kind: "artifact".into(),
                    label: "table.tsv".into(),
                    content: None,
                },
                ContextPacketReference {
                    id: "attempt-1".into(),
                    kind: "agent_result".into(),
                    label: "Analyst answer".into(),
                    content: Some("Selected answer".into()),
                },
            ],
            10_000,
        )
        .unwrap();

        assert_eq!(selected.receipt.artifact_ids, vec!["artifact-1"]);
        assert_eq!(selected.receipt.prior_result_attempt_ids, vec!["attempt-1"]);
    }

    #[test]
    fn content_hash_is_stable_and_changes_with_visible_content() {
        let first =
            build_context_packet("question", &[(1, Message::user("one"))], vec![], 10_000).unwrap();
        let same =
            build_context_packet("question", &[(1, Message::user("one"))], vec![], 10_000).unwrap();
        let changed =
            build_context_packet("question", &[(1, Message::user("two"))], vec![], 10_000).unwrap();

        assert_eq!(first.packet.content_hash, same.packet.content_hash);
        assert_ne!(first.packet.content_hash, changed.packet.content_hash);
        assert_eq!(first.packet.content_hash, first.receipt.content_hash);
    }

    #[test]
    fn redacts_structured_env_quoted_and_private_key_secrets_before_hashing() {
        let private_key =
            "-----BEGIN PRIVATE KEY-----\nPRIVATE_KEY_BODY_741\n-----END PRIVATE KEY-----";
        let messages = vec![
            (
                1,
                Message::user(
                    "OPENAI_API_KEY=env-secret-value AWS_ACCESS_KEY=generic-key-value password='two word password'",
                ),
            ),
            (
                2,
                Message::assistant(format!("Credential block:\n{private_key}")),
            ),
        ];
        let references = vec![ContextPacketReference {
            id: "reference-1".into(),
            kind: "quote".into(),
            label: "Authorization: Bearer 'bearer two word secret'".into(),
            content: Some(r#"{"api_key":"json two word secret"}"#.into()),
        }];

        let built = build_context_packet(
            r#"Review {"refresh_token":"question two word secret"}"#,
            &messages,
            references,
            10_000,
        )
        .unwrap();
        let serialized = serde_json::to_string(&built).unwrap();

        for raw_secret in [
            "env-secret-value",
            "generic-key-value",
            "two word password",
            "PRIVATE_KEY_BODY_741",
            "bearer two word secret",
            "json two word secret",
            "question two word secret",
        ] {
            assert!(
                !serialized.contains(raw_secret),
                "secret leaked into packet or receipt: {raw_secret}"
            );
        }
        assert!(built.receipt.excluded.secret_fragments >= 6);
        assert_eq!(built.packet.status, ContextPacketStatus::Degraded);
    }

    #[test]
    fn redacts_escaped_quote_json_secret_without_leaking_suffix() {
        let raw_secret = r#"abc\"SECRET_TAIL_741"#;
        let built = build_context_packet(
            &format!(r#"Review {{"password":"{raw_secret}"}}"#),
            &[],
            vec![],
            10_000,
        )
        .unwrap();
        let serialized = serde_json::to_string(&built).unwrap();

        assert!(!serialized.contains("SECRET_TAIL_741"));
        assert!(serialized.contains("[REDACTED]"));
        assert_eq!(built.packet.status, ContextPacketStatus::Degraded);
    }

    #[test]
    fn explicit_scopes_select_exact_visible_message_sequences() {
        let messages = (1..=10)
            .map(|sequence| {
                (
                    sequence,
                    if sequence % 2 == 0 {
                        Message::assistant(format!("assistant-{sequence}"))
                    } else {
                        Message::user(format!("user-{sequence}"))
                    },
                )
            })
            .collect::<Vec<_>>();

        let question_only = build_context_packet_for_scope(
            "question",
            &messages,
            vec![],
            ContextPacketScope::QuestionOnly,
            10_000,
        )
        .unwrap();
        let recent = build_context_packet_for_scope(
            "question",
            &messages,
            vec![],
            ContextPacketScope::RecentVisible8,
            10_000,
        )
        .unwrap();
        let full = build_context_packet_for_scope(
            "question",
            &messages,
            vec![],
            ContextPacketScope::FullVisible,
            10_000,
        )
        .unwrap();

        assert!(question_only.packet.messages.is_empty());
        assert!(question_only.receipt.included_message_sequences.is_empty());
        assert_eq!(
            recent.receipt.included_message_sequences,
            (3..=10).collect::<Vec<_>>()
        );
        assert_eq!(
            full.receipt.included_message_sequences,
            (1..=10).collect::<Vec<_>>()
        );
        assert_eq!(question_only.packet.scope, ContextPacketScope::QuestionOnly);
        assert_eq!(recent.receipt.scope, ContextPacketScope::RecentVisible8);
    }

    #[test]
    fn recent_visible_scope_uses_the_public_contract_name() {
        let serialized = serde_json::to_string(&ContextPacketScope::RecentVisible8).unwrap();
        assert_eq!(serialized, "\"recent_visible_8\"");
        assert_eq!(
            serde_json::from_str::<ContextPacketScope>("\"recent_visible_8\"").unwrap(),
            ContextPacketScope::RecentVisible8
        );
        assert_eq!(
            serde_json::from_str::<ContextPacketScope>("\"recent_visible8\"").unwrap(),
            ContextPacketScope::RecentVisible8
        );
    }

    #[test]
    fn question_only_remains_available_when_full_visible_is_over_budget() {
        let messages = vec![(1, Message::user("x".repeat(500)))];
        let full = build_context_packet_for_scope(
            "question",
            &messages,
            vec![],
            ContextPacketScope::FullVisible,
            100,
        )
        .unwrap();
        let question_only = build_context_packet_for_scope(
            "question",
            &messages,
            vec![],
            ContextPacketScope::QuestionOnly,
            100,
        )
        .unwrap();

        assert_eq!(full.packet.status, ContextPacketStatus::Blocked);
        assert_ne!(question_only.packet.status, ContextPacketStatus::Blocked);
    }
}
