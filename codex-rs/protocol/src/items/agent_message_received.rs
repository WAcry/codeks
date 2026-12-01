// codeks 0049: typed deliveries in the receiving agent's turn history.
use crate::AgentPath;
use crate::ResponseItemId;
use crate::protocol::InterAgentCommunication;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, TS, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase", export_to = "v2/")]
pub enum AgentMessageKind {
    NewTask,
    Message,
    FinalAnswer,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS, JsonSchema, PartialEq, Eq)]
pub struct AgentMessageReceivedItem {
    pub id: String,
    pub sender: AgentPath,
    pub recipient: AgentPath,
    pub kind: AgentMessageKind,
    /// Plaintext payload, including an explicitly empty message. Omitted for encrypted mail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub text: Option<String>,
}

impl AgentMessageReceivedItem {
    pub fn from_communication(mail: &InterAgentCommunication, id: &ResponseItemId) -> Self {
        let delivery_kind = if mail.trigger_turn {
            AgentMessageKind::NewTask
        } else {
            AgentMessageKind::Message
        };
        let (kind, text) = if mail.encrypted_content.is_some() {
            (delivery_kind, None)
        } else {
            let (kind, payload) =
                native_envelope(mail).unwrap_or((delivery_kind, mail.content.as_str()));
            (kind, Some(payload.to_owned()))
        };
        Self {
            id: id.to_string(),
            sender: mail.author.clone(),
            recipient: mail.recipient.clone(),
            kind,
            text,
        }
    }
}

// Native senders wrap their payload in a model-facing header. Raw injected mail can also
// arrive here, so only unwrap a complete header that agrees with both routing fields.
fn native_envelope(mail: &InterAgentCommunication) -> Option<(AgentMessageKind, &str)> {
    let (message_type, rest) = mail.content.split_once('\n')?;
    let kind = match message_type {
        "Message Type: NEW_TASK" => AgentMessageKind::NewTask,
        "Message Type: MESSAGE" => AgentMessageKind::Message,
        "Message Type: FINAL_ANSWER" => AgentMessageKind::FinalAnswer,
        _ => return None,
    };
    let payload = rest
        .strip_prefix("Task name: ")?
        .strip_prefix(mail.recipient.as_str())?
        .strip_prefix("\nSender: ")?
        .strip_prefix(mail.author.as_str())?
        .strip_prefix("\nPayload:\n")?;
    Some((kind, payload))
}
