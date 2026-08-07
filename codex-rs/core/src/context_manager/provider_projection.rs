use codex_protocol::models::ContentItem;
use codex_protocol::models::FunctionCallOutputBody;
use codex_protocol::models::FunctionCallOutputContentItem;
use codex_protocol::models::ResponseItem;
use std::collections::HashMap;
use std::collections::HashSet;

const DEEPSEEK_PROVIDER_ID: &str = "deepseek";

#[derive(Clone, Copy, Debug)]
pub(crate) struct ProviderProjectionTarget<'a> {
    provider_id: &'a str,
}

impl<'a> ProviderProjectionTarget<'a> {
    pub(crate) fn new(provider_id: &'a str) -> Self {
        Self { provider_id }
    }
}

pub(super) fn project_response_items(
    items: Vec<ResponseItem>,
    provider_by_turn: &HashMap<String, String>,
    target: ProviderProjectionTarget<'_>,
) -> Vec<ResponseItem> {
    let dropped_call_ids = dropped_call_ids_for_projection(&items, target.provider_id);
    items
        .into_iter()
        .filter_map(|item| {
            let item = if target.provider_id == DEEPSEEK_PROVIDER_ID {
                sanitize_deepseek_input_item(item)
            } else {
                item
            };
            if is_orphaned_output_for_projection(&item, &dropped_call_ids) {
                return None;
            }
            let source_provider = item
                .turn_id()
                .and_then(|turn_id| provider_by_turn.get(turn_id))
                .map(String::as_str);
            if !requires_cross_provider_projection(source_provider, target.provider_id) {
                return Some(item);
            }
            project_portable_item(item, target.provider_id)
        })
        .collect()
}

/// Call IDs whose call item is dropped by the DeepSeek projection.
///
/// The outputs of those calls must be dropped in the same pass: normalization
/// treats an output without a matching call as an invariant violation
/// (`error_or_panic`, which panics in dev builds) and would otherwise abort the
/// turn before any request is sent.
fn dropped_call_ids_for_projection(
    items: &[ResponseItem],
    target_provider: &str,
) -> HashSet<String> {
    if target_provider != DEEPSEEK_PROVIDER_ID {
        return HashSet::new();
    }
    items
        .iter()
        .filter_map(|item| match item {
            // Only `apply_patch` custom tool calls survive the DeepSeek projection;
            // Codex namespace tools such as `exec` are unavailable to the model.
            ResponseItem::CustomToolCall { call_id, name, .. } if name != "apply_patch" => {
                Some(call_id.clone())
            }
            // LocalShellCall never survives, and its result is represented by a
            // FunctionCallOutput carrying the same call id.
            ResponseItem::LocalShellCall {
                call_id: Some(call_id),
                ..
            } => Some(call_id.clone()),
            _ => None,
        })
        .collect()
}

fn is_orphaned_output_for_projection(
    item: &ResponseItem,
    dropped_call_ids: &HashSet<String>,
) -> bool {
    if dropped_call_ids.is_empty() {
        return false;
    }
    match item {
        ResponseItem::CustomToolCallOutput { call_id, .. }
        | ResponseItem::FunctionCallOutput { call_id, .. } => dropped_call_ids.contains(call_id),
        _ => false,
    }
}

fn sanitize_deepseek_input_item(mut item: ResponseItem) -> ResponseItem {
    let ResponseItem::FunctionCallOutput { output, .. } = &mut item else {
        return item;
    };
    let FunctionCallOutputBody::ContentItems(content) = &mut output.body else {
        return item;
    };
    content.retain(|item| matches!(item, FunctionCallOutputContentItem::InputText { .. }));
    if content.is_empty() {
        content.push(FunctionCallOutputContentItem::InputText {
            text: "Binary tool output was delivered to the Codex app and is unavailable to this text-only model."
                .to_string(),
        });
    }
    item
}

fn requires_cross_provider_projection(
    source_provider: Option<&str>,
    target_provider: &str,
) -> bool {
    // Rollouts created before per-turn provenance existed were OpenAI-only. Treat absence as
    // OpenAI so they remain native when resumed on OpenAI while still being safely projected
    // when the user explicitly switches an old conversation to DeepSeek.
    let source_provider = source_provider.unwrap_or("openai");
    source_provider != target_provider
        && (source_provider == DEEPSEEK_PROVIDER_ID || target_provider == DEEPSEEK_PROVIDER_ID)
}

fn project_portable_item(mut item: ResponseItem, target_provider: &str) -> Option<ResponseItem> {
    match &mut item {
        ResponseItem::Message {
            id,
            phase,
            internal_chat_message_metadata_passthrough,
            ..
        } => {
            *id = None;
            *phase = None;
            *internal_chat_message_metadata_passthrough = None;
            Some(item)
        }
        ResponseItem::AgentMessage { content, .. } => {
            let text = codex_protocol::models::plaintext_agent_message_content(content)?;
            Some(ResponseItem::Message {
                id: None,
                role: "user".to_string(),
                content: vec![ContentItem::InputText { text }],
                phase: None,
                internal_chat_message_metadata_passthrough: None,
            })
        }
        ResponseItem::FunctionCall {
            id,
            encrypted_function_args,
            internal_chat_message_metadata_passthrough,
            ..
        } => {
            *id = None;
            *encrypted_function_args = None;
            *internal_chat_message_metadata_passthrough = None;
            Some(item)
        }
        ResponseItem::FunctionCallOutput {
            id,
            internal_chat_message_metadata_passthrough,
            ..
        } => {
            *id = None;
            *internal_chat_message_metadata_passthrough = None;
            Some(item)
        }
        ResponseItem::CustomToolCall {
            id,
            name,
            internal_chat_message_metadata_passthrough,
            ..
        } if target_provider != DEEPSEEK_PROVIDER_ID || name == "apply_patch" => {
            *id = None;
            *internal_chat_message_metadata_passthrough = None;
            Some(item)
        }
        ResponseItem::CustomToolCallOutput {
            id,
            internal_chat_message_metadata_passthrough,
            ..
        } => {
            *id = None;
            *internal_chat_message_metadata_passthrough = None;
            Some(item)
        }
        ResponseItem::Reasoning { .. }
        | ResponseItem::AdditionalTools { .. }
        | ResponseItem::LocalShellCall { .. }
        | ResponseItem::ToolSearchCall { .. }
        | ResponseItem::CustomToolCall { .. }
        | ResponseItem::ToolSearchOutput { .. }
        | ResponseItem::WebSearchCall { .. }
        | ResponseItem::ImageGenerationCall { .. }
        | ResponseItem::Compaction { .. }
        | ResponseItem::CompactionTrigger { .. }
        | ResponseItem::ContextCompaction { .. }
        | ResponseItem::Other => None,
    }
}

#[cfg(test)]
#[path = "provider_projection_tests.rs"]
mod tests;
