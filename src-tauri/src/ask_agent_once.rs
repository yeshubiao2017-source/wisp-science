//! Explicit, fresh-session Specialist calls that return persisted Side Answers.
//!
//! Ask-once reuses the dynamic delegation resolver, scheduler, workflow records,
//! and attempts. The only special product semantics are the safe ContextPacket,
//! an exact read-only/no-tool policy, and the fact that results are not injected
//! into the parent conversation automatically.

use crate::{
    acp, delegation_runtime, dynamic_workflow, models, specialists, ActiveProject, AppState,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, io::Read, path::Path, sync::OnceLock};
use tauri::State;
use wisp_core::{
    build_context_packet_for_scope, AgentEvidence, AgentExecutorRef, AgentOrigin,
    AgentSessionPolicy, AgentSpec, AgentWorkspacePolicy, ContextPacket, ContextPacketReference,
    ContextPacketScope, ContextPacketStatus, ContextReceipt, DelegatedTaskProposal, DelegationMode,
    DelegationPlan, PermissionSet, SpecialistSnapshot, DEFAULT_CONTEXT_PACKET_MAX_CHARS,
};
use wisp_store::{
    AgentWorkflow, AgentWorkflowAttempt, AgentWorkflowStatus, ResearchNode, ResearchNodeKind, Store,
};

const ASK_AGENT_ONCE_VERSION: u32 = 1;
const ASK_AGENT_ONCE_STEP: &str = "answer";
const MAX_EXPLICIT_REFERENCES: usize = 16;
const MAX_SELECTED_ARTIFACTS: usize = 8;
const MAX_SELECTED_RESULTS: usize = 8;
const MAX_ARTIFACT_REFERENCE_BYTES: usize = 8_000;

fn adoption_lock() -> &'static tokio::sync::Mutex<()> {
    static LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AskAgentReferenceInput {
    pub(crate) id: String,
    pub(crate) kind: String,
    pub(crate) label: String,
    #[serde(default)]
    pub(crate) content: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AskAgentOnceRequest {
    pub(crate) run_id: String,
    pub(crate) session_id: String,
    pub(crate) question: String,
    pub(crate) specialist_id: String,
    #[serde(default = "default_context_scope")]
    pub(crate) context_scope: ContextPacketScope,
    pub(crate) executor: dynamic_workflow::AgentExecutorSelection,
    #[serde(default)]
    pub(crate) model_id: Option<String>,
    #[serde(default)]
    pub(crate) references: Vec<AskAgentReferenceInput>,
    #[serde(default)]
    pub(crate) artifact_ids: Vec<String>,
    #[serde(default)]
    pub(crate) prior_result_attempt_ids: Vec<String>,
}

fn default_context_scope() -> ContextPacketScope {
    ContextPacketScope::QuestionOnly
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct AskAgentResolution {
    pub(crate) requested_model: Option<String>,
    pub(crate) resolved_model: Option<String>,
    pub(crate) requested_reasoning: Option<String>,
    pub(crate) resolved_reasoning: Option<String>,
    pub(crate) requested_executor: dynamic_workflow::AgentExecutorSelection,
    pub(crate) resolved_executor: dynamic_workflow::AgentExecutorSelection,
    pub(crate) permissions: PermissionSet,
    pub(crate) workspace_policy: String,
    pub(crate) session_policy: String,
    pub(crate) allow_delegation: bool,
    #[serde(default)]
    pub(crate) resolved_configuration: Option<String>,
    #[serde(default)]
    pub(crate) warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AskAgentUsage {
    input_tokens: i64,
    output_tokens: i64,
    tool_calls: i64,
    cost_microunits: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AskAgentOnceCard {
    pub(crate) workflow_id: String,
    pub(crate) attempt_id: String,
    pub(crate) request_id: String,
    pub(crate) question: String,
    pub(crate) specialist_id: String,
    pub(crate) specialist_name: String,
    pub(crate) status: String,
    pub(crate) answer: Option<String>,
    pub(crate) error: Option<String>,
    pub(crate) agent_session_id: Option<String>,
    pub(crate) child_frame_id: Option<String>,
    pub(crate) receipt: ContextReceipt,
    pub(crate) resolution: AskAgentResolution,
    pub(crate) usage: AskAgentUsage,
    pub(crate) created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AskAgentOnceOutcome {
    workflow_id: String,
    status: String,
    card: Option<AskAgentOnceCard>,
    receipt: ContextReceipt,
    error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AskAgentOnceMarker {
    version: u32,
    resolution: AskAgentResolution,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AskAgentAttemptInput {
    ask_agent_once: AskAgentOnceMarker,
    context_packet: ContextPacket,
    context_receipt: ContextReceipt,
}

#[derive(Debug, Default, Deserialize)]
struct RuntimeResolution {
    #[serde(default)]
    resolved_model: Option<String>,
    #[serde(default)]
    resolved_reasoning: Option<String>,
    #[serde(default)]
    resolved_configuration: Option<String>,
    #[serde(default)]
    warnings: Vec<String>,
}

#[tauri::command]
pub(crate) async fn ask_agent_once(
    state: State<'_, AppState>,
    window: tauri::WebviewWindow,
    request: AskAgentOnceRequest,
) -> Result<AskAgentOnceOutcome, String> {
    validate_request(&request)?;
    let project = state.active(window.label());
    let workflow_id = request.run_id.clone();
    let frame_id = root_project_frame(&state.store, &project, &request.session_id).await?;
    let project_activity = state.begin_project_activity(&project.id)?;
    let references = resolve_references(&state.store, &project, &frame_id, &request).await?;
    let messages = state
        .store
        .load_messages_with_seq(&frame_id)
        .await
        .map_err(|error| error.to_string())?;
    let built = build_context_packet_for_scope(
        &request.question,
        &messages,
        references,
        request.context_scope,
        DEFAULT_CONTEXT_PACKET_MAX_CHARS,
    )
    .map_err(|error| error.to_string())?;
    if built.packet.status == ContextPacketStatus::Blocked {
        return Ok(AskAgentOnceOutcome {
            workflow_id,
            status: "blocked".into(),
            card: None,
            error: Some(built.packet.reasons.join(" ")),
            receipt: built.receipt,
        });
    }

    let specialist = specialists::get(&state.store, &request.specialist_id)
        .await
        .ok_or_else(|| "The selected Specialist no longer exists.".to_string())?;
    let specialist_snapshot = snapshot_specialist(&specialist);
    let executor = request.executor.clone().into_ref()?;
    if !matches!(executor, AgentExecutorRef::Native) && request.model_id.is_some() {
        return Err(
            "ACP Agent model and reasoning are resolved from that Agent's saved defaults.".into(),
        );
    }
    let policy = delegation_runtime::ask_agent_once_policy_for_project(
        &state.store,
        &project,
        Some(&frame_id),
        &state.app_data,
    )
    .await?;
    let stored_input = AskAgentAttemptInput {
        ask_agent_once: AskAgentOnceMarker {
            version: ASK_AGENT_ONCE_VERSION,
            resolution: placeholder_resolution(
                &state.store,
                &specialist_snapshot,
                request.model_id.as_deref(),
                &request.executor,
                &executor,
            )
            .await?,
        },
        context_packet: built.packet,
        context_receipt: built.receipt.clone(),
    };
    let task_id = format!("{workflow_id}:{ASK_AGENT_ONCE_STEP}");
    let proposal = DelegatedTaskProposal {
        id: task_id,
        instruction: "Answer the current_question in the supplied ContextPacket once. Use only the visible packet content and explicit references. State material uncertainty; do not claim access to omitted context."
            .into(),
        context_summary:
            "The immutable ContextPacket is in Dependency/input JSON. Hidden transcript, reasoning, raw tool logs, and unselected Agent results are unavailable."
                .into(),
        depends_on: vec![],
        capabilities: vec!["reasoning".into()],
        // Ask Agent Once is intentionally not a Skill/MCP bridge. Upstream now
        // persists resolved Skill bindings on every delegated task, so pin an
        // explicit empty snapshot instead of inheriting any parent bindings.
        skill_bindings: vec![],
        specialist: Some(specialist_snapshot),
        output_schema: Some(json!({
            "type": "object",
            "properties": {
                "answer": {"type": "string", "minLength": 1},
                "summary": {"type": "string", "minLength": 1}
            },
            "required": ["answer", "summary"],
            "additionalProperties": false
        })),
        isolated: false,
        model_id: request.model_id.filter(|value| !value.trim().is_empty()),
        executor: Some(executor),
        budget: Some(delegation_runtime::ask_agent_once_budget()),
        input: serde_json::to_value(&stored_input).map_err(|error| error.to_string())?,
    };
    let mut plan = policy
        .registry
        .resolve_plan_with_id(
            workflow_id.clone(),
            format!("Ask {} once", specialist.name),
            DelegationMode::Automatic,
            1,
            vec![proposal],
            &policy.host,
        )
        .map_err(|error| error.to_string())?
        .into_plan();
    enforce_ask_once_spec(&plan.steps[0].spec)?;
    let resolution = resolved_resolution(
        &state.store,
        &plan.steps[0].spec,
        &request.executor,
        stored_input.ask_agent_once.resolution.clone(),
    )
    .await;
    let mut stored_input = stored_input;
    stored_input.ask_agent_once.resolution = resolution;
    plan.steps[0].input = serde_json::to_value(&stored_input).map_err(|error| error.to_string())?;

    let snapshot = delegation_runtime::persist_ask_agent_once_workflow(
        &state.store,
        &project.id,
        &project.root,
        frame_id,
        &plan,
        &policy.registry,
        &policy.host,
    )
    .await?;
    delegation_runtime::approve_created_automatic_workflow(&state.store, snapshot).await?;
    if !state
        .store
        .transition_agent_workflow_status(
            &workflow_id,
            AgentWorkflowStatus::Approved,
            AgentWorkflowStatus::Running,
        )
        .await
        .map_err(|error| error.to_string())?
    {
        return Err("Ask Agent once could not reserve its durable execution state.".into());
    }
    let store = state.store.clone();
    let run_manager = state.run_manager.clone();
    let runtime_manager = state.runtime_manager.clone();
    let app_data = state.app_data.clone();
    let background_project = project.clone();
    let background_workflow_id = workflow_id.clone();
    tauri::async_runtime::spawn(async move {
        let _project_activity = project_activity;
        if let Err(error) = delegation_runtime::execute_ask_agent_once_workflow(
            &store,
            background_project,
            run_manager,
            runtime_manager,
            app_data,
            &background_workflow_id,
        )
        .await
        {
            tracing::error!(target: "wisp", workflow_id = %background_workflow_id, %error, "Ask Agent once background execution failed");
            for expected in [AgentWorkflowStatus::Approved, AgentWorkflowStatus::Running] {
                if store
                    .transition_agent_workflow_status(
                        &background_workflow_id,
                        expected,
                        AgentWorkflowStatus::Failed,
                    )
                    .await
                    .unwrap_or(false)
                {
                    break;
                }
            }
        }
    });
    Ok(AskAgentOnceOutcome {
        workflow_id,
        status: "accepted".into(),
        card: None,
        receipt: built.receipt,
        error: None,
    })
}

#[tauri::command]
pub(crate) async fn list_ask_agent_once_answers(
    state: State<'_, AppState>,
    window: tauri::WebviewWindow,
    session_id: String,
) -> Result<Vec<AskAgentOnceCard>, String> {
    let project = state.active(window.label());
    let frame_id = root_project_frame(&state.store, &project, &session_id).await?;
    let mut cards = Vec::new();
    for workflow in state
        .store
        .list_agent_workflows(&project.id)
        .await
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter(|workflow| workflow.frame_id.as_deref() == Some(frame_id.as_str()))
    {
        let Ok(plan) = ask_once_plan(&workflow) else {
            continue;
        };
        let Some(attempt) = state
            .store
            .list_agent_workflow_attempts(&workflow.id)
            .await
            .map_err(|error| error.to_string())?
            .into_iter()
            .max_by_key(|attempt| attempt.attempt)
        else {
            continue;
        };
        if let Ok(card) = card_from_attempt(&workflow, &plan, &attempt) {
            cards.push(card);
        }
    }
    cards.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.attempt_id.cmp(&left.attempt_id))
    });
    Ok(cards)
}

#[tauri::command]
pub(crate) async fn get_ask_agent_once_status(
    state: State<'_, AppState>,
    window: tauri::WebviewWindow,
    workflow_id: String,
) -> Result<String, String> {
    let project = state.active(window.label());
    let workflow = state
        .store
        .get_agent_workflow(&workflow_id)
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "Ask Agent once run was not found.".to_string())?;
    if workflow.project_id != project.id || ask_once_plan(&workflow).is_err() {
        return Err("The requested workflow is not an Ask Agent once run.".into());
    }
    Ok(workflow.status.as_str().into())
}

#[tauri::command]
pub(crate) async fn cancel_ask_agent_once(
    state: State<'_, AppState>,
    window: tauri::WebviewWindow,
    workflow_id: String,
) -> Result<bool, String> {
    let project = state.active(window.label());
    cancel_persisted_ask_agent_once(&state.store, &project.id, &workflow_id).await
}

pub(crate) async fn cancel_persisted_ask_agent_once(
    store: &Store,
    project_id: &str,
    workflow_id: &str,
) -> Result<bool, String> {
    loop {
        let workflow = store
            .get_agent_workflow(workflow_id)
            .await
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "Ask Agent once run was not found.".to_string())?;
        if workflow.project_id != project_id || ask_once_plan(&workflow).is_err() {
            return Err("The requested workflow is not an Ask Agent once run.".into());
        }
        match workflow.status {
            AgentWorkflowStatus::Approved => {
                if store
                    .transition_agent_workflow_status(
                        workflow_id,
                        AgentWorkflowStatus::Approved,
                        AgentWorkflowStatus::Cancelled,
                    )
                    .await
                    .map_err(|error| error.to_string())?
                {
                    return Ok(true);
                }
            }
            AgentWorkflowStatus::Running => {
                if store
                    .request_agent_workflow_cancel(workflow_id)
                    .await
                    .map_err(|error| error.to_string())?
                    > 0
                {
                    return Ok(true);
                }
                // A durable acceptance can be Running just before the first
                // attempt transaction lands. Cancel the workflow itself rather
                // than relying on a timing window. If an attempt won the SQLite
                // write race, the second request marks it; if this CAS won,
                // try_create_started_agent_workflow_attempt will fail closed.
                if store
                    .transition_agent_workflow_status(
                        workflow_id,
                        AgentWorkflowStatus::Running,
                        AgentWorkflowStatus::Cancelled,
                    )
                    .await
                    .map_err(|error| error.to_string())?
                {
                    let _ = store
                        .request_agent_workflow_cancel(workflow_id)
                        .await
                        .map_err(|error| error.to_string())?;
                    return Ok(true);
                }
            }
            AgentWorkflowStatus::Cancelled => return Ok(true),
            AgentWorkflowStatus::Draft
            | AgentWorkflowStatus::Succeeded
            | AgentWorkflowStatus::Failed => return Ok(false),
        }
    }
}

#[tauri::command]
pub(crate) async fn save_ask_agent_once_artifact(
    state: State<'_, AppState>,
    window: tauri::WebviewWindow,
    session_id: String,
    attempt_id: String,
) -> Result<String, String> {
    let project = state.active(window.label());
    let (frame_id, card) =
        side_answer_for_adoption(&state.store, &project, &session_id, &attempt_id).await?;
    let _project_activity = state.begin_project_activity(&project.id)?;
    persist_side_answer_artifact(&state.store, &state.app_data, &project.id, &frame_id, &card)
        .await
        .map(|adoption| adoption.id)
}

fn adoption_id(kind: &str, attempt_id: &str) -> String {
    format!(
        "ask-agent-once-{kind}-{:x}",
        Sha256::digest(attempt_id.as_bytes())
    )
}

fn side_answer_artifact_id(attempt_id: &str) -> String {
    adoption_id("artifact", attempt_id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ArtifactAdoption {
    id: String,
    created: bool,
}

async fn persist_side_answer_artifact(
    store: &Store,
    app_data: &Path,
    project_id: &str,
    frame_id: &str,
    card: &AskAgentOnceCard,
) -> Result<ArtifactAdoption, String> {
    let artifact_id = side_answer_artifact_id(&card.attempt_id);
    let _adoption_guard = adoption_lock().lock().await;
    if existing_side_answer_artifact(store, &artifact_id, project_id, frame_id).await? {
        return Ok(ArtifactAdoption {
            id: artifact_id,
            created: false,
        });
    }

    let filename = format!("{artifact_id}.md");
    let directory = app_data.join("side-answer-artifacts");
    tokio::fs::create_dir_all(&directory)
        .await
        .map_err(|error| format!("Could not create Side Answer artifact storage: {error}"))?;
    let path = directory.join(&filename);
    tokio::fs::write(&path, side_answer_markdown(&card)?)
        .await
        .map_err(|error| format!("Could not write Side Answer artifact: {error}"))?;
    if let Err(error) = store
        .save_artifact(
            &artifact_id,
            project_id,
            frame_id,
            &filename,
            "text/markdown",
            &path.to_string_lossy(),
        )
        .await
    {
        if existing_side_answer_artifact(store, &artifact_id, project_id, frame_id).await? {
            return Ok(ArtifactAdoption {
                id: artifact_id,
                created: true,
            });
        }
        let _ = tokio::fs::remove_file(&path).await;
        return Err(format!("Could not register Side Answer artifact: {error}"));
    }
    Ok(ArtifactAdoption {
        id: artifact_id,
        created: true,
    })
}

async fn existing_side_answer_artifact(
    store: &Store,
    artifact_id: &str,
    project_id: &str,
    frame_id: &str,
) -> Result<bool, String> {
    let Some(existing) = store
        .get_artifact_detail(artifact_id)
        .await
        .map_err(|error| format!("Could not inspect Side Answer artifact: {error}"))?
    else {
        return Ok(false);
    };
    if existing.project_id != project_id
        || existing.session_id != frame_id
        || existing.kind != "text/markdown"
    {
        return Err("Side Answer artifact identity belongs to another context.".into());
    }
    Ok(true)
}

#[tauri::command]
pub(crate) async fn record_ask_agent_once_decision(
    state: State<'_, AppState>,
    window: tauri::WebviewWindow,
    session_id: String,
    attempt_id: String,
) -> Result<String, String> {
    let project = state.active(window.label());
    let (_frame_id, card) =
        side_answer_for_adoption(&state.store, &project, &session_id, &attempt_id).await?;
    let _project_activity = state.begin_project_activity(&project.id)?;
    let node = side_answer_decision(&project.id, &card)?;
    state
        .store
        .save_research_node(&node)
        .await
        .map_err(|error| format!("Could not record Side Answer decision: {error}"))?;
    Ok(node.id)
}

async fn side_answer_for_adoption(
    store: &Store,
    project: &ActiveProject,
    session_id: &str,
    attempt_id: &str,
) -> Result<(String, AskAgentOnceCard), String> {
    let frame_id = root_project_frame(store, project, session_id).await?;
    let attempt = store
        .get_agent_workflow_attempt(attempt_id)
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "Side Answer attempt was not found.".to_string())?;
    let workflow = store
        .get_agent_workflow(&attempt.workflow_id)
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "Side Answer workflow was not found.".to_string())?;
    if workflow.project_id != project.id || workflow.frame_id.as_deref() != Some(frame_id.as_str())
    {
        return Err("Side Answer belongs to another project or conversation.".into());
    }
    let plan = ask_once_plan(&workflow)?;
    let card = card_from_attempt(&workflow, &plan, &attempt)?;
    if card.status != "succeeded" || card.answer.is_none() {
        return Err("Only a successful Side Answer can be adopted.".into());
    }
    Ok((frame_id, card))
}

fn side_answer_markdown(card: &AskAgentOnceCard) -> Result<String, String> {
    let answer = card
        .answer
        .as_deref()
        .ok_or_else(|| "Side Answer has no safe answer text.".to_string())?;
    Ok(format!(
        "# Side Answer\n\n- Specialist: {}\n- Question: {}\n- Attempt: `{}`\n- Context: `{}`\n\n## Answer\n\n{}\n",
        card.specialist_name,
        card.question,
        card.attempt_id,
        card.receipt.content_hash,
        answer
    ))
}

fn side_answer_decision(project_id: &str, card: &AskAgentOnceCard) -> Result<ResearchNode, String> {
    let answer = card
        .answer
        .as_deref()
        .ok_or_else(|| "Side Answer has no safe answer text.".to_string())?;
    let mut node = ResearchNode::new(
        adoption_id("decision", &card.attempt_id),
        project_id,
        ResearchNodeKind::Decision,
        format!(
            "Side Answer: {}",
            card.question.chars().take(100).collect::<String>()
        ),
    )
    .map_err(|error| error.to_string())?;
    node.ref_id = Some(card.attempt_id.clone());
    node.metadata_json = json!({
        "source": "ask_agent_once",
        "attempt_id": card.attempt_id,
        "workflow_id": card.workflow_id,
        "specialist_id": card.specialist_id,
        "specialist_name": card.specialist_name,
        "question": card.question,
        "answer": answer,
        "context_hash": card.receipt.content_hash,
    })
    .to_string();
    Ok(node)
}

fn validate_request(request: &AskAgentOnceRequest) -> Result<(), String> {
    if !valid_run_id(&request.run_id) {
        return Err("Ask Agent once run_id is invalid.".into());
    }
    if request.session_id.trim().is_empty()
        || request.question.trim().is_empty()
        || request.specialist_id.trim().is_empty()
    {
        return Err("Conversation, question, and Specialist are required.".into());
    }
    if request.references.len() > MAX_EXPLICIT_REFERENCES
        || request.artifact_ids.len() > MAX_SELECTED_ARTIFACTS
        || request.prior_result_attempt_ids.len() > MAX_SELECTED_RESULTS
    {
        return Err("Too many explicit Ask Agent once references.".into());
    }
    for reference in &request.references {
        if reference.id.trim().is_empty()
            || reference.kind.trim().is_empty()
            || reference.label.trim().is_empty()
            || matches!(reference.kind.as_str(), "artifact" | "agent_result")
        {
            return Err("Explicit references require id/kind/label and cannot impersonate Artifact or AgentResult references.".into());
        }
    }
    Ok(())
}

fn valid_run_id(value: &str) -> bool {
    value.starts_with("ask-once-")
        && value.len() <= 80
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}

async fn root_project_frame(
    store: &Store,
    project: &ActiveProject,
    frame_id: &str,
) -> Result<String, String> {
    let root = store
        .root_frame_id(frame_id)
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "Conversation was not found.".to_string())?;
    let project_id = store
        .frame_project_id(&root)
        .await
        .map_err(|error| error.to_string())?;
    if project_id.as_deref() != Some(project.id.as_str()) {
        return Err("Conversation does not belong to the active project.".into());
    }
    Ok(root)
}

async fn resolve_references(
    store: &Store,
    project: &ActiveProject,
    frame_id: &str,
    request: &AskAgentOnceRequest,
) -> Result<Vec<ContextPacketReference>, String> {
    let mut references = request
        .references
        .iter()
        .map(|reference| ContextPacketReference {
            id: reference.id.clone(),
            kind: reference.kind.clone(),
            label: reference.label.clone(),
            content: reference.content.clone(),
        })
        .collect::<Vec<_>>();
    for artifact_id in &request.artifact_ids {
        let artifact = store
            .get_artifact_detail(artifact_id)
            .await
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("Selected Artifact no longer exists: {artifact_id}"))?;
        if artifact.project_id != project.id {
            return Err(format!(
                "Selected Artifact does not belong to the active project: {artifact_id}"
            ));
        }
        if artifact.session_id != frame_id {
            return Err(format!(
                "Selected Artifact belongs to another conversation: {artifact_id}"
            ));
        }
        let root = project.root.clone();
        let path = artifact.path.clone();
        let kind = artifact.kind.clone();
        let content = tokio::task::spawn_blocking(move || {
            read_bounded_artifact_reference(&root, &path, &kind)
        })
        .await
        .map_err(|error| format!("Selected Artifact preview task failed: {error}"))??;
        references.push(ContextPacketReference {
            id: artifact.id,
            kind: "artifact".into(),
            label: artifact.name,
            content: Some(content),
        });
    }
    for attempt_id in &request.prior_result_attempt_ids {
        let attempt = store
            .get_agent_workflow_attempt(attempt_id)
            .await
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("Selected Agent result no longer exists: {attempt_id}"))?;
        let workflow = store
            .get_agent_workflow(&attempt.workflow_id)
            .await
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "Selected Agent result lost its workflow.".to_string())?;
        let workflow_frame = workflow
            .frame_id
            .as_deref()
            .ok_or_else(|| "Selected Agent result has no parent conversation.".to_string())?;
        if workflow.project_id != project.id || workflow_frame != frame_id {
            return Err("Selected Agent result belongs to another conversation.".into());
        }
        let plan = ask_once_plan(&workflow)?;
        let answer = answer_from_output(&attempt.output_json)
            .ok_or_else(|| "Selected Agent result has no safe Side Answer text.".to_string())?;
        let specialist_name = specialist_identity(&plan.steps[0].spec).1;
        references.push(ContextPacketReference {
            id: attempt.id,
            kind: "agent_result".into(),
            label: format!("{specialist_name} Side Answer"),
            content: Some(answer),
        });
    }
    let mut ids = HashSet::new();
    if references
        .iter()
        .any(|reference| !ids.insert(reference.id.as_str()))
    {
        return Err("Ask Agent once references contain duplicate IDs.".into());
    }
    Ok(references)
}

fn read_bounded_artifact_reference(
    project_root: &Path,
    path: &str,
    content_type: &str,
) -> Result<String, String> {
    let content_type = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if !content_type.starts_with("text/")
        && !matches!(
            content_type.as_str(),
            "application/json"
                | "application/ld+json"
                | "application/csv"
                | "application/tab-separated-values"
                | "application/xml"
                | "application/yaml"
                | "application/x-yaml"
        )
    {
        return Err(format!(
            "Selected Artifact is not a supported text format ({content_type})."
        ));
    }
    let real = wisp_tools::safety::validate_file_path(project_root, path)?;
    if !real.is_file() {
        return Err(format!("Selected Artifact is not an existing file: {path}"));
    }
    let file = std::fs::File::open(&real)
        .map_err(|error| format!("Selected Artifact could not be opened: {error}"))?;
    let mut bytes = Vec::with_capacity(MAX_ARTIFACT_REFERENCE_BYTES.saturating_add(1));
    file.take((MAX_ARTIFACT_REFERENCE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Selected Artifact could not be read: {error}"))?;
    if bytes.len() > MAX_ARTIFACT_REFERENCE_BYTES {
        return Err(format!(
            "Selected Artifact exceeds the {MAX_ARTIFACT_REFERENCE_BYTES}-byte Ask Agent once limit; choose a smaller text Artifact."
        ));
    }
    String::from_utf8(bytes).map_err(|_| "Selected Artifact is not valid UTF-8 text.".to_string())
}

fn snapshot_specialist(specialist: &specialists::Specialist) -> SpecialistSnapshot {
    SpecialistSnapshot {
        id: specialist.id.clone(),
        name: specialist.name.clone(),
        instructions: specialist.instructions.clone(),
        model_id: (!specialist.model_id.trim().is_empty()).then(|| specialist.model_id.clone()),
        skills: specialist.skills.clone(),
        connectors: specialist.connectors.clone(),
    }
}

async fn placeholder_resolution(
    store: &Store,
    specialist: &SpecialistSnapshot,
    requested_model: Option<&str>,
    requested_executor: &dynamic_workflow::AgentExecutorSelection,
    executor: &AgentExecutorRef,
) -> Result<AskAgentResolution, String> {
    let (requested_model, requested_reasoning) = match executor {
        AgentExecutorRef::Native => {
            let model = requested_model
                .map(str::to_string)
                .or_else(|| specialist.model_id.clone());
            let reasoning = model_reasoning(store, model.as_deref()).await;
            (model, reasoning)
        }
        AgentExecutorRef::Acp { profile_id } => {
            let profile = acp::profiles(store)
                .await
                .into_iter()
                .find(|profile| profile.id == *profile_id)
                .ok_or_else(|| "The selected ACP Agent no longer exists.".to_string())?;
            acp::profile_default_model_and_reasoning(&profile)
        }
        AgentExecutorRef::External { .. } => {
            return Err("External Ask Agent once executors are not available in v0.".into())
        }
    };
    Ok(AskAgentResolution {
        requested_model: requested_model.clone(),
        resolved_model: requested_model,
        requested_reasoning: requested_reasoning.clone(),
        resolved_reasoning: requested_reasoning,
        requested_executor: requested_executor.clone(),
        resolved_executor: requested_executor.clone(),
        permissions: PermissionSet::default(),
        workspace_policy: "unresolved".into(),
        session_policy: "new".into(),
        allow_delegation: false,
        resolved_configuration: None,
        warnings: vec![],
    })
}

async fn resolved_resolution(
    store: &Store,
    spec: &AgentSpec,
    requested_executor: &dynamic_workflow::AgentExecutorSelection,
    mut resolution: AskAgentResolution,
) -> AskAgentResolution {
    resolution.resolved_model.clone_from(&spec.model);
    resolution.resolved_executor = spec
        .executor
        .as_ref()
        .map(dynamic_workflow::AgentExecutorSelection::from_ref)
        .unwrap_or_else(|| requested_executor.clone());
    resolution.permissions = spec.permissions.clone();
    resolution.workspace_policy = workspace_policy_name(spec.workspace_policy).into();
    resolution.session_policy = session_policy_name(spec.session_policy).into();
    resolution.allow_delegation = spec.allow_delegation;
    if matches!(spec.executor, Some(AgentExecutorRef::Native)) {
        resolution.resolved_reasoning = model_reasoning(store, spec.model.as_deref()).await;
        if resolution.requested_model.is_some()
            && resolution.requested_model.as_ref() != spec.model.as_ref()
        {
            resolution.warnings.push(format!(
                "Requested model '{}' was unavailable; resolved to '{}'.",
                resolution.requested_model.as_deref().unwrap_or_default(),
                spec.model.as_deref().unwrap_or("none")
            ));
        }
    }
    resolution
}

async fn model_reasoning(store: &Store, profile_id: Option<&str>) -> Option<String> {
    let profile_id = profile_id?;
    models::delegation_profiles(store)
        .await
        .into_iter()
        .find(|profile| profile.id == profile_id)
        .map(|profile| profile.reasoning_effort)
        .filter(|value| !value.trim().is_empty())
}

fn enforce_ask_once_spec(spec: &AgentSpec) -> Result<(), String> {
    if spec.session_policy != AgentSessionPolicy::New
        || spec.workspace_policy != Some(AgentWorkspacePolicy::SharedReadOnly)
        || spec.allow_delegation
        || !spec.permissions.tools.is_empty()
        || !spec.permissions.paths.is_empty()
        || spec.permissions.write
        || spec.permissions.execute
        || spec.permissions.network
        || spec.budget.max_tool_calls != Some(0)
    {
        return Err("Ask Agent once resolved outside its no-tool, read-only v0 boundary.".into());
    }
    Ok(())
}

fn workspace_policy_name(policy: Option<AgentWorkspacePolicy>) -> &'static str {
    match policy {
        Some(AgentWorkspacePolicy::SharedReadOnly) => "shared_read_only",
        Some(AgentWorkspacePolicy::SerializedMutation) => "serialized_mutation",
        Some(AgentWorkspacePolicy::Isolated) => "isolated",
        None => "unresolved",
    }
}

fn session_policy_name(policy: AgentSessionPolicy) -> &'static str {
    match policy {
        AgentSessionPolicy::New => "new",
        AgentSessionPolicy::ReuseIfAvailable => "reuse_if_available",
        AgentSessionPolicy::RequireExisting => "require_existing",
    }
}

fn ask_once_plan(workflow: &AgentWorkflow) -> Result<DelegationPlan, String> {
    let plan: DelegationPlan = serde_json::from_str(&workflow.plan_json)
        .map_err(|_| "Workflow is not a supported dynamic Agent plan.".to_string())?;
    plan.validate()
        .map_err(|_| "Workflow is not a supported dynamic Agent plan.".to_string())?;
    if plan.id != workflow.id || plan.steps.len() != 1 || !is_ask_once_input(&plan.steps[0].input) {
        return Err("Workflow is not an Ask Agent once run.".into());
    }
    Ok(plan)
}

fn is_ask_once_input(input: &Value) -> bool {
    input
        .get("ask_agent_once")
        .and_then(Value::as_object)
        .and_then(|marker| marker.get("version"))
        .and_then(Value::as_u64)
        == Some(u64::from(ASK_AGENT_ONCE_VERSION))
}

fn card_from_attempt(
    workflow: &AgentWorkflow,
    plan: &DelegationPlan,
    attempt: &AgentWorkflowAttempt,
) -> Result<AskAgentOnceCard, String> {
    let input: AskAgentAttemptInput =
        serde_json::from_str(&attempt.request_json).map_err(|error| error.to_string())?;
    if input.ask_agent_once.version != ASK_AGENT_ONCE_VERSION {
        return Err("Unsupported Ask Agent once attempt version.".into());
    }
    let spec = &plan.steps[0].spec;
    let (specialist_id, specialist_name) = specialist_identity(spec);
    let mut resolution = input.ask_agent_once.resolution;
    apply_runtime_resolution(&mut resolution, &attempt.evidence_json);
    Ok(AskAgentOnceCard {
        workflow_id: workflow.id.clone(),
        attempt_id: attempt.id.clone(),
        request_id: attempt.request_id.clone(),
        question: input.context_packet.current_question,
        specialist_id,
        specialist_name,
        status: attempt.status.as_str().into(),
        answer: answer_from_output(&attempt.output_json),
        error: attempt.error.clone(),
        agent_session_id: attempt.agent_session_id.clone(),
        child_frame_id: attempt.child_frame_id.clone(),
        receipt: input.context_receipt,
        resolution,
        usage: AskAgentUsage {
            input_tokens: attempt.input_tokens,
            output_tokens: attempt.output_tokens,
            tool_calls: attempt.tool_calls,
            cost_microunits: attempt.cost_microunits,
        },
        created_at: attempt.created_at,
    })
}

fn specialist_identity(spec: &AgentSpec) -> (String, String) {
    match &spec.origin {
        AgentOrigin::Specialist(specialist) => (specialist.id.clone(), specialist.name.clone()),
        AgentOrigin::Temporary => (spec.agent_id.clone(), spec.name.clone()),
    }
}

fn answer_from_output(raw: &str) -> Option<String> {
    let output: Value = serde_json::from_str(raw).ok()?;
    output
        .pointer("/data/answer")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn apply_runtime_resolution(resolution: &mut AskAgentResolution, evidence_json: &str) {
    let evidence = serde_json::from_str::<Vec<AgentEvidence>>(evidence_json).unwrap_or_default();
    let Some(runtime) = evidence
        .iter()
        .rev()
        .find(|item| item.kind == "executor_resolution")
        .and_then(|item| serde_json::from_str::<RuntimeResolution>(&item.summary).ok())
    else {
        return;
    };
    if runtime.resolved_model.is_some() {
        resolution.resolved_model = runtime.resolved_model;
    }
    if runtime.resolved_reasoning.is_some() {
        resolution.resolved_reasoning = runtime.resolved_reasoning;
    }
    if runtime.resolved_configuration.is_some() {
        resolution.resolved_configuration = runtime.resolved_configuration;
    }
    resolution.warnings.extend(runtime.warnings);
    resolution.warnings.sort();
    resolution.warnings.dedup();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn safe_card_fixture() -> AskAgentOnceCard {
        AskAgentOnceCard {
            workflow_id: "ask-once-test".into(),
            attempt_id: "attempt-safe".into(),
            request_id: "request-safe".into(),
            question: "Choose the conservative interpretation?".into(),
            specialist_id: "reviewer".into(),
            specialist_name: "Reviewer".into(),
            status: "succeeded".into(),
            answer: Some("Use the conservative interpretation.".into()),
            error: Some("PRIVATE_RAW_ERROR".into()),
            agent_session_id: Some("PRIVATE_SESSION".into()),
            child_frame_id: Some("PRIVATE_CHILD".into()),
            receipt: ContextReceipt {
                version: 1,
                scope: ContextPacketScope::FullVisible,
                included_message_sequences: vec![1, 2],
                included_reference_ids: vec![],
                artifact_ids: vec![],
                prior_result_attempt_ids: vec![],
                excluded: wisp_core::ContextExclusionCounts::default(),
                char_count: 40,
                estimated_tokens: 10,
                max_chars: 10_000,
                content_hash: "sha256:safe".into(),
                status: ContextPacketStatus::Complete,
                reasons: vec![],
            },
            resolution: AskAgentResolution {
                requested_model: None,
                resolved_model: None,
                requested_reasoning: None,
                resolved_reasoning: None,
                requested_executor: dynamic_workflow::AgentExecutorSelection {
                    kind: "native".into(),
                    profile_id: None,
                },
                resolved_executor: dynamic_workflow::AgentExecutorSelection {
                    kind: "native".into(),
                    profile_id: None,
                },
                permissions: PermissionSet::default(),
                workspace_policy: "shared_read_only".into(),
                session_policy: "new".into(),
                allow_delegation: false,
                resolved_configuration: None,
                warnings: vec!["PRIVATE_TOOL_OUTPUT".into()],
            },
            usage: AskAgentUsage {
                input_tokens: 10,
                output_tokens: 5,
                tool_calls: 0,
                cost_microunits: 0,
            },
            created_at: 1,
        }
    }

    #[test]
    fn run_ids_are_bounded_and_unambiguous() {
        assert!(valid_run_id("ask-once-123-abc"));
        assert!(!valid_run_id("workflow-123"));
        assert!(!valid_run_id("ask-once-UPPER"));
        assert!(!valid_run_id(&format!("ask-once-{}", "x".repeat(100))));
    }

    #[test]
    fn safe_answer_extraction_never_uses_raw_response_or_evidence() {
        let output = json!({
            "summary": "summary",
            "data": {"answer": "Safe Side Answer"},
            "evidence": [{"summary": "PRIVATE_TOOL_OUTPUT"}]
        });
        assert_eq!(
            answer_from_output(&output.to_string()).as_deref(),
            Some("Safe Side Answer")
        );
        assert!(answer_from_output(r#"{"summary":"no answer"}"#).is_none());
        assert!(answer_from_output(r#"{"answer":"unenveloped"}"#).is_none());
    }

    #[test]
    fn explicit_artifact_and_decision_use_only_safe_card_fields() {
        let card = safe_card_fixture();
        let markdown = side_answer_markdown(&card).unwrap();
        let decision = side_answer_decision("project", &card).unwrap();

        assert!(markdown.contains("Use the conservative interpretation."));
        assert!(!markdown.contains("PRIVATE_RAW_ERROR"));
        assert!(!markdown.contains("PRIVATE_TOOL_OUTPUT"));
        assert!(!markdown.contains("PRIVATE_SESSION"));
        assert!(decision.metadata_json.contains("attempt-safe"));
        assert!(decision
            .metadata_json
            .contains("Use the conservative interpretation."));
        assert!(!decision.metadata_json.contains("PRIVATE_RAW_ERROR"));
        assert!(!decision.metadata_json.contains("PRIVATE_TOOL_OUTPUT"));
        assert!(!decision.metadata_json.contains("PRIVATE_CHILD"));
    }

    #[test]
    fn adoption_ids_are_stable_per_attempt_and_kind() {
        let card = safe_card_fixture();
        let repeated = safe_card_fixture();
        let mut other = safe_card_fixture();
        other.attempt_id = "attempt-other".into();

        assert_eq!(
            side_answer_artifact_id(&card.attempt_id),
            side_answer_artifact_id(&repeated.attempt_id)
        );
        assert_ne!(
            side_answer_artifact_id(&card.attempt_id),
            side_answer_artifact_id(&other.attempt_id)
        );
        assert_eq!(
            side_answer_decision("project", &card).unwrap().id,
            side_answer_decision("project", &repeated).unwrap().id
        );
        assert_ne!(
            side_answer_artifact_id(&card.attempt_id),
            side_answer_decision("project", &card).unwrap().id
        );
    }

    #[tokio::test]
    async fn artifact_references_are_text_bounded_and_scoped_to_the_parent_conversation() {
        let root = std::env::temp_dir().join(format!(
            "wisp-ask-once-artifact-reference-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let store = Store::open(&root.join("wisp.sqlite")).await.unwrap();
        store
            .create_project("project", "Project", &root.to_string_lossy())
            .await
            .unwrap();
        for frame in ["frame-a", "frame-b"] {
            store
                .create_frame(frame, "project", frame, "model")
                .await
                .unwrap();
        }
        let a_path = root.join("a.tsv");
        let b_path = root.join("b.tsv");
        std::fs::write(&a_path, "gene\tvalue\nA\t1\n").unwrap();
        std::fs::write(&b_path, "gene\tvalue\nB\t2\n").unwrap();
        store
            .save_artifact(
                "artifact-a",
                "project",
                "frame-a",
                "a.tsv",
                "text/tab-separated-values",
                &a_path.to_string_lossy(),
            )
            .await
            .unwrap();
        store
            .save_artifact(
                "artifact-b",
                "project",
                "frame-b",
                "b.tsv",
                "text/tab-separated-values",
                &b_path.to_string_lossy(),
            )
            .await
            .unwrap();
        let project = ActiveProject {
            id: "project".into(),
            root: root.clone(),
            skills: std::sync::Arc::new(wisp_skills::SkillIndex::load(&[])),
            memory: std::sync::Arc::new(wisp_core::MemoryManager::new(&root)),
        };
        let mut request = AskAgentOnceRequest {
            run_id: "ask-once-artifact-test".into(),
            session_id: "frame-a".into(),
            question: "Inspect the selected table".into(),
            specialist_id: "reviewer".into(),
            context_scope: ContextPacketScope::QuestionOnly,
            executor: dynamic_workflow::AgentExecutorSelection {
                kind: "native".into(),
                profile_id: None,
            },
            model_id: None,
            references: vec![],
            artifact_ids: vec!["artifact-b".into()],
            prior_result_attempt_ids: vec![],
        };

        let error = resolve_references(&store, &project, "frame-a", &request)
            .await
            .unwrap_err();
        assert!(error.contains("another conversation"));

        request.artifact_ids = vec!["artifact-a".into()];
        let references = resolve_references(&store, &project, "frame-a", &request)
            .await
            .unwrap();
        assert_eq!(references.len(), 1);
        assert_eq!(
            references[0].content.as_deref(),
            Some("gene\tvalue\nA\t1\n")
        );

        let too_large = root.join("too-large.txt");
        std::fs::write(&too_large, "x".repeat(MAX_ARTIFACT_REFERENCE_BYTES + 1)).unwrap();
        assert!(
            read_bounded_artifact_reference(&root, &too_large.to_string_lossy(), "text/plain")
                .unwrap_err()
                .contains("exceeds")
        );

        drop(store);
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn repeated_and_concurrent_adoption_creates_one_artifact_and_decision() {
        let root =
            std::env::temp_dir().join(format!("wisp-ask-once-adoption-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let store = Store::open(&root.join("wisp.sqlite")).await.unwrap();
        store
            .create_project("project", "Project", &root.to_string_lossy())
            .await
            .unwrap();
        store
            .create_frame("frame", "project", "Wisp", "model")
            .await
            .unwrap();
        let card = safe_card_fixture();

        let (first, second) = tokio::join!(
            persist_side_answer_artifact(&store, &root, "project", "frame", &card),
            persist_side_answer_artifact(&store, &root, "project", "frame", &card),
        );
        let first = first.unwrap();
        let second = second.unwrap();
        assert_eq!(first.id, second.id);
        assert_ne!(first.created, second.created);
        assert_eq!(store.list_artifacts("frame").await.unwrap().len(), 1);
        assert_eq!(
            store
                .latest_artifact_version(&first.id)
                .await
                .unwrap()
                .unwrap()
                .version_number,
            1
        );

        let decision = side_answer_decision("project", &card).unwrap();
        let (first_decision, second_decision) = tokio::join!(
            store.save_research_node(&decision),
            store.save_research_node(&decision),
        );
        first_decision.unwrap();
        second_decision.unwrap();
        let decisions = store
            .list_research_nodes("project", Some(ResearchNodeKind::Decision))
            .await
            .unwrap();
        assert_eq!(decisions.len(), 1);
        assert_eq!(decisions[0].id, decision.id);

        drop(store);
        let reopened = Store::open(&root.join("wisp.sqlite")).await.unwrap();
        let after_reopen =
            persist_side_answer_artifact(&reopened, &root, "project", "frame", &card)
                .await
                .unwrap();
        assert_eq!(after_reopen.id, first.id);
        assert!(!after_reopen.created);
        assert_eq!(reopened.list_artifacts("frame").await.unwrap().len(), 1);
        assert_eq!(
            reopened
                .latest_artifact_version(&first.id)
                .await
                .unwrap()
                .unwrap()
                .version_number,
            1
        );
        assert_eq!(
            reopened
                .list_research_nodes("project", Some(ResearchNodeKind::Decision))
                .await
                .unwrap()
                .len(),
            1
        );
        drop(reopened);
        let _ = std::fs::remove_dir_all(root);
    }
}
