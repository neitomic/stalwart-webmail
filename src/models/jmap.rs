use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

/// Helper to deserialize null as empty vec
fn null_to_empty_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let opt = Option::<Vec<T>>::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

/// Helper to deserialize null as empty option vec
fn null_to_empty_option_vec<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let opt = Option::<Vec<T>>::deserialize(deserializer)?;
    Ok(opt.filter(|v| !v.is_empty()))
}

/// JMAP Session information
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JmapSession {
    pub api_url: String,
    pub account_id: String,
    #[serde(default)]
    pub primary_accounts: HashMap<String, String>,
}

/// Mailbox (folder like Inbox, Sent, etc.)
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mailbox {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default)]
    pub total_emails: u32,
    #[serde(default)]
    pub unread_emails: u32,
    #[serde(default)]
    pub sort_order: u32,
}

/// Thread object from JMAP
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    pub id: String,
    pub email_ids: Vec<String>,
}

/// Email object from JMAP
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Email {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    #[serde(default)]
    pub mailbox_ids: HashMap<String, bool>,
    #[serde(default, deserialize_with = "null_to_empty_vec")]
    pub from: Vec<EmailAddress>,
    #[serde(default, deserialize_with = "null_to_empty_vec")]
    pub to: Vec<EmailAddress>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub preview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_at: Option<String>,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub keywords: HashMap<String, bool>,
    #[serde(default)]
    pub has_attachment: bool,
}

/// Email address with optional name
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EmailAddress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub email: String,
}

/// Full email with body content for detail view
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmailFull {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    #[serde(default)]
    pub mailbox_ids: HashMap<String, bool>,
    #[serde(default, deserialize_with = "null_to_empty_vec")]
    pub from: Vec<EmailAddress>,
    #[serde(default, deserialize_with = "null_to_empty_vec")]
    pub to: Vec<EmailAddress>,
    #[serde(default, deserialize_with = "null_to_empty_vec")]
    pub cc: Vec<EmailAddress>,
    #[serde(default, deserialize_with = "null_to_empty_vec")]
    pub bcc: Vec<EmailAddress>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_at: Option<String>,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub keywords: HashMap<String, bool>,
    #[serde(default)]
    pub has_attachment: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_values: Option<HashMap<String, BodyValue>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "null_to_empty_option_vec"
    )]
    pub text_body: Option<Vec<BodyPart>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "null_to_empty_option_vec"
    )]
    pub html_body: Option<Vec<BodyPart>>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        deserialize_with = "null_to_empty_option_vec"
    )]
    pub attachments: Option<Vec<BodyPart>>,
    /// Message-ID header for email threading
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<Vec<String>>,
    /// In-Reply-To header for threading
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_reply_to: Option<Vec<String>>,
    /// References header for threading
    #[serde(skip_serializing_if = "Option::is_none")]
    pub references: Option<Vec<String>>,
}

/// Body value content
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyValue {
    pub value: String,
    #[serde(default)]
    pub is_encoding_problem: bool,
    #[serde(default)]
    pub is_truncated: bool,
}

/// Body part (text, html, or attachment)
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyPart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blob_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charset: Option<String>,
}

impl EmailFull {
    /// Get plain text body content
    pub fn get_text_body(&self) -> Option<String> {
        self.text_body.as_ref().and_then(|parts| {
            parts.first().and_then(|part| {
                part.part_id.as_ref().and_then(|part_id| {
                    self.body_values
                        .as_ref()
                        .and_then(|values| values.get(part_id).map(|v| v.value.clone()))
                })
            })
        })
    }

    /// Get HTML body content
    pub fn get_html_body(&self) -> Option<String> {
        self.html_body.as_ref().and_then(|parts| {
            parts.first().and_then(|part| {
                part.part_id.as_ref().and_then(|part_id| {
                    self.body_values
                        .as_ref()
                        .and_then(|values| values.get(part_id).map(|v| v.value.clone()))
                })
            })
        })
    }

    /// Get list of attachments
    pub fn get_attachments(&self) -> Vec<Attachment> {
        self.attachments
            .as_ref()
            .map(|parts| {
                parts
                    .iter()
                    .filter_map(|part| {
                        Some(Attachment {
                            id: part.blob_id.clone()?,
                            name: part.name.clone().unwrap_or_else(|| "unnamed".to_string()),
                            content_type: part
                                .content_type
                                .clone()
                                .unwrap_or_else(|| "application/octet-stream".to_string()),
                            size: part.size.unwrap_or(0),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Attachment metadata
#[derive(Debug, Clone)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub content_type: String,
    pub size: u64,
}

/// Thread with emails for display
#[derive(Debug, Clone)]
pub struct ThreadWithEmails {
    pub thread_id: String,
    pub emails: Vec<Email>,
    pub unread: bool,
    pub starred: bool,
    pub has_attachment: bool,
}

impl ThreadWithEmails {
    /// Get the most recent email in the thread
    pub fn latest_email(&self) -> Option<&Email> {
        self.emails.first()
    }

    /// Get thread subject from latest email
    pub fn subject(&self) -> String {
        self.latest_email()
            .and_then(|e| e.subject.clone())
            .unwrap_or_else(|| "(No subject)".to_string())
    }

    /// Get sender from latest email
    pub fn sender(&self) -> String {
        self.latest_email()
            .and_then(|e| e.from.first())
            .map(|addr| addr.name.clone().unwrap_or_else(|| addr.email.clone()))
            .unwrap_or_else(|| "Unknown".to_string())
    }

    /// Get preview text from latest email
    pub fn preview(&self) -> String {
        self.latest_email()
            .and_then(|e| e.preview.clone())
            .unwrap_or_default()
    }

    /// Get timestamp from latest email
    pub fn timestamp(&self) -> String {
        self.latest_email()
            .and_then(|e| e.received_at.clone())
            .unwrap_or_default()
    }

    /// Get email count in thread
    pub fn email_count(&self) -> usize {
        self.emails.len()
    }
}

/// JMAP request structure
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JmapRequest {
    pub using: Vec<String>,
    pub method_calls: Vec<MethodCall>,
}

/// JMAP method call (invocation)
#[derive(Debug, Serialize, Deserialize)]
pub struct MethodCall(pub String, pub serde_json::Value, pub String);

/// JMAP response structure
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JmapResponse {
    pub method_responses: Vec<MethodResponse>,
    #[serde(default)]
    pub session_state: Option<String>,
}

/// JMAP method response
#[derive(Debug, Deserialize)]
pub struct MethodResponse(pub String, pub serde_json::Value, pub String);

/// Generic JMAP get response
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetResponse<T> {
    pub account_id: String,
    pub state: String,
    pub list: Vec<T>,
    #[serde(default)]
    pub not_found: Vec<String>,
}

/// Generic JMAP query response
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryResponse {
    pub account_id: String,
    pub query_state: String,
    pub can_calculate_changes: bool,
    pub position: u32,
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub total: Option<u32>,
    #[serde(default)]
    pub limit: Option<u32>,
}

/// JMAP Identity (user's email address for sending)
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Identity {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    pub email: String,
    #[serde(default)]
    pub reply_to: Option<Vec<EmailAddress>>,
    #[serde(default)]
    pub bcc: Option<Vec<EmailAddress>>,
    #[serde(default)]
    pub text_signature: Option<String>,
    #[serde(default)]
    pub html_signature: Option<String>,
    #[serde(default)]
    pub may_delete: bool,
}
