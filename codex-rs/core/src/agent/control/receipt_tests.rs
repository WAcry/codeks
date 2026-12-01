// codeks 0049: verify that receipts preserve native payloads and encrypted mail stays opaque.
use super::*;
use crate::session_prefix::format_inter_agent_completion_message;
use codex_protocol::ResponseItemId;
use codex_protocol::items::AgentMessageKind;
use codex_protocol::items::AgentMessageReceivedItem;
use codex_protocol::protocol::AgentStatus;
use pretty_assertions::assert_eq;

#[test]
fn native_mail_receipts_preserve_routing_and_exact_payload() {
    let sender = AgentPath::root();
    let recipient = sender.join("worker").expect("worker path");
    let id = ResponseItemId::with_suffix("amsg", "input");
    let payload = "\nTask name: /root/another\nPayload:\n  line\r\n";
    for (mode, kind, text) in [
        (
            MessageDeliveryMode::TriggerTurn,
            AgentMessageKind::NewTask,
            payload,
        ),
        (
            MessageDeliveryMode::QueueOnly,
            AgentMessageKind::Message,
            "",
        ),
    ] {
        let mail = AgentMessage::Plaintext(text.to_owned()).into_communication(
            sender.clone(),
            recipient.clone(),
            mode,
        );
        assert_eq!(
            AgentMessageReceivedItem::from_communication(&mail, &id),
            AgentMessageReceivedItem {
                id: id.to_string(),
                sender: sender.clone(),
                recipient: recipient.clone(),
                kind,
                text: Some(text.to_owned()),
            }
        );
    }

    let result = format_inter_agent_completion_message(
        sender.clone(),
        recipient.clone(),
        &AgentStatus::Completed(Some(payload.to_owned())),
    )
    .expect("completed turn has a final answer");
    let mail =
        InterAgentCommunication::new(recipient.clone(), sender.clone(), Vec::new(), result, false);
    assert_eq!(
        AgentMessageReceivedItem::from_communication(&mail, &id),
        AgentMessageReceivedItem {
            id: id.to_string(),
            sender: recipient,
            recipient: sender,
            kind: AgentMessageKind::FinalAnswer,
            text: Some(payload.to_owned()),
        }
    );
}

#[test]
fn raw_and_encrypted_mail_receipts_respect_delivery_content() {
    let sender = AgentPath::root();
    let recipient = sender.join("worker").expect("worker path");
    let id = ResponseItemId::with_suffix("amsg", "input");
    // A header with different routing is part of the raw message.
    let raw = "Message Type: FINAL_ANSWER\nTask name: /root/other\nSender: /root\nPayload:\ntext";
    let mut mail =
        InterAgentCommunication::new(sender, recipient, Vec::new(), raw.to_owned(), false);
    let receipt = AgentMessageReceivedItem::from_communication(&mail, &id);
    assert_eq!(receipt.kind, AgentMessageKind::Message);
    assert_eq!(receipt.text.as_deref(), Some(raw));

    mail.encrypted_content = Some("opaque content".to_owned());
    for (trigger_turn, kind) in [
        (true, AgentMessageKind::NewTask),
        (false, AgentMessageKind::Message),
    ] {
        mail.trigger_turn = trigger_turn;
        let receipt = AgentMessageReceivedItem::from_communication(&mail, &id);
        assert_eq!(receipt.kind, kind);
        assert_eq!(receipt.text, None);
    }
}
