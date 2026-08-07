use super::*;
use codex_protocol::ResponseItemId;
use codex_protocol::models::FunctionCallOutputPayload;
use codex_protocol::models::InternalChatMessageMetadataPassthrough;
use codex_protocol::models::ReasoningItemContent;
use codex_protocol::protocol::RolloutItem;
use codex_protocol::protocol::RolloutLine;

fn metadata(turn_id: &str) -> Option<InternalChatMessageMetadataPassthrough> {
    Some(InternalChatMessageMetadataPassthrough {
        turn_id: Some(turn_id.to_string()),
    })
}

fn reasoning(turn_id: &str, id: &str, text: &str) -> ResponseItem {
    ResponseItem::Reasoning {
        id: Some(ResponseItemId::from_server(id.to_string())),
        summary: Vec::new(),
        content: Some(vec![ReasoningItemContent::ReasoningText {
            text: text.to_string(),
        }]),
        encrypted_content: None,
        internal_chat_message_metadata_passthrough: metadata(turn_id),
    }
}

fn assistant_message(turn_id: &str, id: &str, text: &str) -> ResponseItem {
    ResponseItem::Message {
        id: Some(ResponseItemId::from_server(id.to_string())),
        role: "assistant".to_string(),
        content: vec![ContentItem::OutputText {
            text: text.to_string(),
        }],
        phase: None,
        internal_chat_message_metadata_passthrough: metadata(turn_id),
    }
}

fn function_pair(turn_id: &str, item_id: &str, call_id: &str) -> Vec<ResponseItem> {
    vec![
        ResponseItem::FunctionCall {
            id: Some(ResponseItemId::from_server(item_id.to_string())),
            name: "lookup".to_string(),
            namespace: None,
            arguments: "{}".to_string(),
            encrypted_function_args: Some(vec!["secret".to_string()]),
            call_id: call_id.to_string(),
            internal_chat_message_metadata_passthrough: metadata(turn_id),
        },
        ResponseItem::FunctionCallOutput {
            id: Some(ResponseItemId::from_server("fco_native".to_string())),
            call_id: call_id.to_string(),
            output: FunctionCallOutputPayload::from_text("ok".to_string()),
            internal_chat_message_metadata_passthrough: metadata(turn_id),
        },
    ]
}

fn custom_tool_pair(turn_id: &str, call_id: &str, name: &str) -> Vec<ResponseItem> {
    vec![
        ResponseItem::CustomToolCall {
            id: Some(ResponseItemId::from_server(format!("ctc_{call_id}"))),
            status: Some("completed".to_string()),
            call_id: call_id.to_string(),
            name: name.to_string(),
            namespace: Some("codex".to_string()),
            input: "{}".to_string(),
            internal_chat_message_metadata_passthrough: metadata(turn_id),
        },
        ResponseItem::CustomToolCallOutput {
            id: Some(ResponseItemId::from_server(format!("ctco_{call_id}"))),
            call_id: call_id.to_string(),
            name: Some(name.to_string()),
            output: FunctionCallOutputPayload::from_text(format!("output for {call_id}")),
            internal_chat_message_metadata_passthrough: metadata(turn_id),
        },
    ]
}

fn local_shell_pair(turn_id: &str, call_id: &str) -> Vec<ResponseItem> {
    vec![
        ResponseItem::LocalShellCall {
            id: Some(ResponseItemId::from_server(format!("lsc_{call_id}"))),
            call_id: Some(call_id.to_string()),
            status: codex_protocol::models::LocalShellStatus::Completed,
            action: codex_protocol::models::LocalShellAction::Exec(
                codex_protocol::models::LocalShellExecAction {
                    command: vec!["echo".to_string(), "hi".to_string()],
                    timeout_ms: None,
                    working_directory: None,
                    env: None,
                    user: None,
                },
            ),
            internal_chat_message_metadata_passthrough: metadata(turn_id),
        },
        ResponseItem::FunctionCallOutput {
            id: Some(ResponseItemId::from_server(format!("fco_{call_id}"))),
            call_id: call_id.to_string(),
            output: FunctionCallOutputPayload::from_text("hi".to_string()),
            internal_chat_message_metadata_passthrough: metadata(turn_id),
        },
    ]
}

fn parse_jsonl_fixture(jsonl: &str) -> (Vec<ResponseItem>, HashMap<String, String>) {
    let mut items = Vec::new();
    let mut provider_by_turn = HashMap::new();
    for line in jsonl.lines().filter(|line| !line.trim().is_empty()) {
        let rollout_line: RolloutLine = serde_json::from_str(line).expect("valid rollout JSONL");
        match rollout_line.item {
            RolloutItem::ResponseItem(item) => items.push(item),
            RolloutItem::TurnContext(context) => {
                if let Some((turn_id, provider)) = context.turn_id.zip(context.model_provider) {
                    provider_by_turn.insert(turn_id, provider);
                }
            }
            RolloutItem::SessionMeta(_)
            | RolloutItem::InterAgentCommunication(_)
            | RolloutItem::InterAgentCommunicationMetadata { .. }
            | RolloutItem::Compacted(_)
            | RolloutItem::WorldState(_)
            | RolloutItem::EventMsg(_) => {}
        }
    }
    (items, provider_by_turn)
}

#[test]
fn same_provider_preserves_native_reasoning_even_with_rs_prefix() {
    let item = reasoning("ds-turn", "rs_deepseek_native", "private ds thought");
    let providers = HashMap::from([("ds-turn".to_string(), "deepseek".to_string())]);

    let projected = project_response_items(
        vec![item.clone()],
        &providers,
        ProviderProjectionTarget::new("deepseek"),
    );

    assert_eq!(projected, vec![item]);
}

#[test]
fn deepseek_receives_text_only_tool_outputs_while_app_keeps_binary_events() {
    let item = ResponseItem::FunctionCallOutput {
        id: None,
        call_id: "image-call".to_string(),
        output: FunctionCallOutputPayload {
            body: FunctionCallOutputBody::ContentItems(vec![
                FunctionCallOutputContentItem::InputImage {
                    image_url: "data:image/png;base64,AAAA".to_string(),
                    detail: None,
                },
                FunctionCallOutputContentItem::InputText {
                    text: "saved to /tmp/image.png".to_string(),
                },
            ]),
            success: Some(true),
        },
        internal_chat_message_metadata_passthrough: metadata("ds-turn"),
    };
    let providers = HashMap::from([("ds-turn".to_string(), "deepseek".to_string())]);

    let projected = project_response_items(
        vec![item],
        &providers,
        ProviderProjectionTarget::new("deepseek"),
    );

    assert!(matches!(
        projected.as_slice(),
        [ResponseItem::FunctionCallOutput {
            output: FunctionCallOutputPayload {
                body: FunctionCallOutputBody::ContentItems(content),
                ..
            },
            ..
        }] if content == &vec![FunctionCallOutputContentItem::InputText {
            text: "saved to /tmp/image.png".to_string(),
        }]
    ));
}

#[test]
fn deepseek_to_openai_drops_reasoning_and_ids_but_keeps_call_id_pair() {
    let mut items = vec![reasoning(
        "ds-turn",
        "rs_same_prefix_as_openai",
        "do not bridge this",
    )];
    items.push(assistant_message("ds-turn", "msg_ds", "visible answer"));
    items.extend(function_pair("ds-turn", "fc_ds", "call_ds_original"));
    let providers = HashMap::from([("ds-turn".to_string(), "deepseek".to_string())]);

    let projected =
        project_response_items(items, &providers, ProviderProjectionTarget::new("openai"));

    assert_eq!(projected.len(), 3);
    assert!(matches!(
        &projected[0],
        ResponseItem::Message { id: None, content, .. }
            if content == &vec![ContentItem::OutputText { text: "visible answer".to_string() }]
    ));
    assert!(matches!(
        &projected[1],
        ResponseItem::FunctionCall {
            id: None,
            call_id,
            encrypted_function_args: None,
            ..
        } if call_id == "call_ds_original"
    ));
    assert!(matches!(
        &projected[2],
        ResponseItem::FunctionCallOutput { id: None, call_id, .. }
            if call_id == "call_ds_original"
    ));
}

#[test]
fn openai_to_deepseek_drops_reasoning_and_private_fields() {
    let mut items = vec![reasoning("gpt-turn", "rs_openai", "gpt reasoning")];
    items.extend(function_pair(
        "gpt-turn",
        "fc_openai",
        "call_openai_original",
    ));
    let providers = HashMap::from([("gpt-turn".to_string(), "openai".to_string())]);

    let projected =
        project_response_items(items, &providers, ProviderProjectionTarget::new("deepseek"));

    assert_eq!(projected.len(), 2);
    assert!(matches!(
        &projected[0],
        ResponseItem::FunctionCall {
            id: None,
            call_id,
            encrypted_function_args: None,
            internal_chat_message_metadata_passthrough: None,
            ..
        } if call_id == "call_openai_original"
    ));
    assert!(matches!(
        &projected[1],
        ResponseItem::FunctionCallOutput { id: None, call_id, .. }
            if call_id == "call_openai_original"
    ));
}

#[test]
fn mixed_history_projects_only_foreign_turns() {
    let ds_reasoning = reasoning("ds-turn", "rs_ds", "ds native");
    let gpt_reasoning = reasoning("gpt-turn", "rs_gpt", "gpt private");
    let ds_message = assistant_message("ds-turn", "msg_ds", "ds answer");
    let gpt_message = assistant_message("gpt-turn", "msg_gpt", "gpt answer");
    let providers = HashMap::from([
        ("ds-turn".to_string(), "deepseek".to_string()),
        ("gpt-turn".to_string(), "openai".to_string()),
    ]);

    let projected = project_response_items(
        vec![
            gpt_reasoning,
            gpt_message,
            ds_reasoning.clone(),
            ds_message.clone(),
        ],
        &providers,
        ProviderProjectionTarget::new("deepseek"),
    );

    assert_eq!(projected.len(), 3);
    assert!(matches!(
        &projected[0],
        ResponseItem::Message { id: None, .. }
    ));
    assert_eq!(projected[1], ds_reasoning);
    assert_eq!(projected[2], ds_message);
}

#[test]
fn legacy_openai_items_remain_native_for_openai() {
    let item = reasoning("legacy-turn", "rs_ambiguous", "legacy reasoning");

    let projected = project_response_items(
        vec![item.clone()],
        &HashMap::new(),
        ProviderProjectionTarget::new("openai"),
    );

    assert_eq!(projected, vec![item]);
}

#[test]
fn legacy_openai_items_are_projected_when_switching_to_deepseek() {
    let reasoning = reasoning("legacy-turn", "rs_openai_legacy", "legacy reasoning");
    let message = assistant_message("legacy-turn", "msg_openai_legacy", "legacy answer");

    let projected = project_response_items(
        vec![reasoning, message],
        &HashMap::new(),
        ProviderProjectionTarget::new("deepseek"),
    );

    assert_eq!(projected.len(), 1);
    assert!(matches!(
        &projected[0],
        ResponseItem::Message { id: None, .. }
    ));
}

#[test]
fn jsonl_legacy_and_tagged_openai_are_both_native_for_openai() {
    for fixture in [
        include_str!("fixtures/legacy_openai.jsonl"),
        include_str!("fixtures/tagged_openai.jsonl"),
    ] {
        let (items, providers) = parse_jsonl_fixture(fixture);
        let projected = project_response_items(
            items.clone(),
            &providers,
            ProviderProjectionTarget::new("openai"),
        );
        assert_eq!(projected, items);
    }
}

#[test]
fn jsonl_deepseek_rs_ids_do_not_override_provider_provenance() {
    let (items, providers) = parse_jsonl_fixture(include_str!("fixtures/tagged_deepseek.jsonl"));

    let same_provider = project_response_items(
        items.clone(),
        &providers,
        ProviderProjectionTarget::new("deepseek"),
    );
    assert_eq!(same_provider, items);

    let openai = project_response_items(items, &providers, ProviderProjectionTarget::new("openai"));
    assert_eq!(openai.len(), 3);
    assert!(
        openai
            .iter()
            .all(|item| !matches!(item, ResponseItem::Reasoning { .. }))
    );
    assert!(matches!(
        &openai[0],
        ResponseItem::FunctionCall { call_id, .. } if call_id == "call_deepseek_original"
    ));
    assert!(matches!(
        &openai[1],
        ResponseItem::FunctionCallOutput { call_id, .. } if call_id == "call_deepseek_original"
    ));
}

#[test]
fn jsonl_mixed_history_ignores_log_lines_and_projects_per_target() {
    let (items, providers) = parse_jsonl_fixture(include_str!("fixtures/mixed_providers.jsonl"));
    assert_eq!(items.len(), 4, "event_msg must not become model input");

    let deepseek = project_response_items(
        items.clone(),
        &providers,
        ProviderProjectionTarget::new("deepseek"),
    );
    assert_eq!(deepseek.len(), 3);
    assert!(matches!(
        &deepseek[0],
        ResponseItem::Message { id: None, content, .. }
            if content == &vec![ContentItem::OutputText { text: "gpt answer".to_string() }]
    ));
    assert!(
        matches!(&deepseek[1], ResponseItem::Reasoning { id: Some(id), .. } if id.as_str() == "rs_ds")
    );

    let openai = project_response_items(items, &providers, ProviderProjectionTarget::new("openai"));
    assert_eq!(openai.len(), 3);
    assert!(
        matches!(&openai[0], ResponseItem::Reasoning { id: Some(id), .. } if id.as_str() == "rs_gpt")
    );
    assert!(matches!(
        &openai[2],
        ResponseItem::Message { id: None, content, .. }
            if content == &vec![ContentItem::OutputText { text: "ds answer".to_string() }]
    ));
}

#[test]
fn deepseek_projection_does_not_orphan_dropped_custom_tool_outputs() {
    let providers = HashMap::from([("gpt-turn".to_string(), "openai".to_string())]);
    let mut items = Vec::new();
    items.extend(custom_tool_pair("gpt-turn", "call_exec_1", "exec"));
    items.extend(custom_tool_pair("gpt-turn", "call_exec_2", "exec"));
    items.extend(custom_tool_pair("gpt-turn", "call_apply_patch_1", "apply_patch"));

    let projected = project_response_items(
        items,
        &providers,
        ProviderProjectionTarget::new("deepseek"),
    );

    let remaining_calls: Vec<&str> = projected
        .iter()
        .filter_map(|item| match item {
            ResponseItem::CustomToolCall { call_id, .. } => Some(call_id.as_str()),
            _ => None,
        })
        .collect();
    let remaining_outputs: Vec<&str> = projected
        .iter()
        .filter_map(|item| match item {
            ResponseItem::CustomToolCallOutput { call_id, .. } => Some(call_id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(remaining_calls, vec!["call_apply_patch_1"]);
    assert_eq!(remaining_outputs, vec!["call_apply_patch_1"]);

    // Normalization must not find orphaned outputs for the dropped exec calls.
    // In dev builds an orphan triggers `error_or_panic`, which aborts the turn.
    let mut normalized = projected;
    crate::context_manager::normalize::remove_orphan_outputs(&mut normalized);
    assert_eq!(normalized.len(), 2);
}

#[test]
fn deepseek_projection_drops_local_shell_outputs_with_their_calls() {
    let providers = HashMap::from([("gpt-turn".to_string(), "openai".to_string())]);
    let mut items = Vec::new();
    items.extend(local_shell_pair("gpt-turn", "call_shell_1"));
    items.extend(function_pair("gpt-turn", "fc_native_1", "call_fn_1"));

    let projected = project_response_items(
        items,
        &providers,
        ProviderProjectionTarget::new("deepseek"),
    );

    let remaining_function_outputs: Vec<&str> = projected
        .iter()
        .filter_map(|item| match item {
            ResponseItem::FunctionCallOutput { call_id, .. } => Some(call_id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(remaining_function_outputs, vec!["call_fn_1"]);
    assert!(
        projected
            .iter()
            .all(|item| !matches!(item, ResponseItem::LocalShellCall { .. }))
    );

    let mut normalized = projected;
    crate::context_manager::normalize::remove_orphan_outputs(&mut normalized);
    assert_eq!(normalized.len(), 2);
}
