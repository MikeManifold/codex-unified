use super::*;
use crate::tools::context::ToolCallSource;
use codex_protocol::AgentPath;

#[test]
fn deepseek_plaintext_dialect_uses_plaintext_communication() {
    let author = AgentPath::root();
    let recipient = AgentPath::root().join("worker").expect("worker path");
    let communication = communication_from_tool_message(
        author.clone(),
        recipient.clone(),
        "第一条消息就是你的任务".to_string(),
        &ToolCallSource::Direct,
        /*trigger_turn*/ true,
        /*plaintext_dialect*/ true,
    );
    assert!(communication.encrypted_content.is_none());
    assert!(communication.content.contains("Message Type: NEW_TASK"));
    assert!(communication.content.contains("第一条消息就是你的任务"));
}

#[test]
fn openai_dialect_keeps_encrypted_communication_for_model_tool_calls() {
    let author = AgentPath::root();
    let recipient = AgentPath::root().join("worker").expect("worker path");
    let communication = communication_from_tool_message(
        author,
        recipient,
        "secret payload".to_string(),
        &ToolCallSource::Direct,
        /*trigger_turn*/ true,
        /*plaintext_dialect*/ false,
    );
    assert!(communication.encrypted_content.is_some());
    assert!(communication.content.is_empty());
}
