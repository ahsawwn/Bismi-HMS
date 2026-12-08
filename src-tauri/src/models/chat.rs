use serde::{Deserialize, Serialize};

/// One chat message as clients see it. A deleted message keeps its row and
/// place in the thread but its body (and quote text) come back empty.
/// Stamps are UTC `YYYY-MM-DD HH:MM:SS`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: i64,
    pub group_id: i64,
    pub sender_id: i64,
    pub sender_name: String,
    pub body: String,
    pub reply_to_id: Option<i64>,
    pub reply_to_sender_name: Option<String>,
    pub reply_to_body: Option<String>,
    pub reply_to_deleted: bool,
    pub created_at: String,
    pub edited_at: Option<String>,
    pub deleted_at: Option<String>,
}

/// A group in the chat list, with what the badge and preview need.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatGroup {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub group_type: String,
    pub role: Option<String>,
    pub ward_id: Option<i64>,
    pub created_by: Option<i64>,
    pub member_count: i64,
    pub unread_count: i64,
    pub last_message_id: Option<i64>,
    pub last_message_at: Option<String>,
    pub last_message_preview: Option<String>,
    pub last_sender_name: Option<String>,
    /// The actor may add and remove members (admin or the group's creator,
    /// never on a role group, whose members follow the role).
    pub can_manage: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMember {
    pub user_id: i64,
    pub full_name: String,
    pub role: String,
    pub role_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatUnread {
    pub group_id: i64,
    pub unread_count: i64,
}

/// A page of a thread, oldest first. `has_more` = older messages exist.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatPage {
    pub messages: Vec<ChatMessage>,
    pub has_more: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateChatGroupInput {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// `custom` (anyone), `role` or `ward` (admin only). Defaults to custom.
    #[serde(default)]
    pub group_type: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub ward_id: Option<i64>,
    #[serde(default)]
    pub member_ids: Vec<i64>,
}

/// Someone who can be added to a group.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatUserOption {
    pub id: i64,
    pub full_name: String,
    pub role: String,
    pub role_label: String,
}
