use crate::models::jmap::*;
use gloo_net::http::Request;
use serde_json::json;
use std::collections::HashMap;

/// JMAP error type
#[derive(Debug, Clone)]
pub struct JmapError {
    pub message: String,
}

impl std::fmt::Display for JmapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl From<gloo_net::Error> for JmapError {
    fn from(err: gloo_net::Error) -> Self {
        JmapError {
            message: format!("Network error: {}", err),
        }
    }
}

impl From<serde_json::Error> for JmapError {
    fn from(err: serde_json::Error) -> Self {
        JmapError {
            message: format!("JSON error: {}", err),
        }
    }
}

/// Get JMAP session information
pub async fn get_session(server_url: &str, access_token: &str) -> Result<JmapSession, JmapError> {
    let url = format!("{}/jmap/session", server_url.trim_end_matches('/'));

    let response = Request::get(&url)
        .header("Authorization", &format!("Bearer {}", access_token))
        .header("Accept", "application/json")
        .send()
        .await?;

    if !response.ok() {
        return Err(JmapError {
            message: format!("Failed to get session: HTTP {}", response.status()),
        });
    }

    let session_data: serde_json::Value = response.json().await?;

    // Extract required fields from session
    let api_url = session_data["apiUrl"]
        .as_str()
        .ok_or_else(|| JmapError {
            message: "Missing apiUrl in session".to_string(),
        })?
        .to_string();

    let primary_accounts = session_data["primaryAccounts"]
        .as_object()
        .and_then(|obj| serde_json::from_value(serde_json::Value::Object(obj.clone())).ok())
        .unwrap_or_default();

    // Get mail account ID
    let account_id = session_data["primaryAccounts"]["urn:ietf:params:jmap:mail"]
        .as_str()
        .ok_or_else(|| JmapError {
            message: "No mail account found in session".to_string(),
        })?
        .to_string();

    Ok(JmapSession {
        api_url,
        account_id,
        primary_accounts,
    })
}

/// Make a JMAP API request
pub(super) async fn jmap_request(
    session: &JmapSession,
    access_token: &str,
    request: JmapRequest,
) -> Result<JmapResponse, JmapError> {
    let response = Request::post(&session.api_url)
        .header("Authorization", &format!("Bearer {}", access_token))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .json(&request)?
        .send()
        .await?;

    if !response.ok() {
        return Err(JmapError {
            message: format!("JMAP request failed: HTTP {}", response.status()),
        });
    }

    let jmap_response: JmapResponse = response.json().await?;
    Ok(jmap_response)
}

/// Get user identities
pub async fn get_identities(
    session: &JmapSession,
    access_token: &str,
) -> Result<Vec<crate::models::jmap::Identity>, JmapError> {
    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:submission".to_string(),
        ],
        method_calls: vec![MethodCall(
            "Identity/get".to_string(),
            json!({
                "accountId": session.account_id,
            }),
            "a".to_string(),
        )],
    };

    let response = jmap_request(session, access_token, request).await?;

    // Parse first method response
    if let Some(method_resp) = response.method_responses.first() {
        if method_resp.0 == "Identity/get" {
            let get_response: GetResponse<crate::models::jmap::Identity> =
                serde_json::from_value(method_resp.1.clone())?;
            return Ok(get_response.list);
        }
    }

    Err(JmapError {
        message: "Invalid response from Identity/get".to_string(),
    })
}

/// Find mailbox ID by role
pub fn find_mailbox_by_role(mailboxes: &[Mailbox], role: &str) -> Option<String> {
    mailboxes
        .iter()
        .find(|m| m.role.as_deref() == Some(role))
        .map(|m| m.id.clone())
}

/// Get all mailboxes
pub async fn get_mailboxes(
    session: &JmapSession,
    access_token: &str,
) -> Result<Vec<Mailbox>, JmapError> {
    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
        ],
        method_calls: vec![MethodCall(
            "Mailbox/get".to_string(),
            json!({
                "accountId": session.account_id,
                "properties": ["id", "name", "role", "totalEmails", "unreadEmails", "sortOrder"]
            }),
            "a".to_string(),
        )],
    };

    let response = jmap_request(session, access_token, request).await?;

    // Parse first method response
    if let Some(method_resp) = response.method_responses.first() {
        if method_resp.0 == "Mailbox/get" {
            let get_response: GetResponse<Mailbox> = serde_json::from_value(method_resp.1.clone())?;
            return Ok(get_response.list);
        }
    }

    Err(JmapError {
        message: "Invalid response from Mailbox/get".to_string(),
    })
}

/// Query email IDs in a mailbox
async fn query_emails(
    session: &JmapSession,
    access_token: &str,
    mailbox_id: &str,
    limit: u32,
) -> Result<Vec<String>, JmapError> {
    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
        ],
        method_calls: vec![MethodCall(
            "Email/query".to_string(),
            json!({
                "accountId": session.account_id,
                "filter": {
                    "inMailbox": mailbox_id
                },
                "sort": [{
                    "property": "receivedAt",
                    "isAscending": false
                }],
                "limit": limit,
                "collapseThreads": true
            }),
            "a".to_string(),
        )],
    };

    let response = jmap_request(session, access_token, request).await?;

    if let Some(method_resp) = response.method_responses.first() {
        if method_resp.0 == "Email/query" {
            let query_response: QueryResponse = serde_json::from_value(method_resp.1.clone())?;
            return Ok(query_response.ids);
        }
    }

    Err(JmapError {
        message: "Invalid response from Email/query".to_string(),
    })
}

/// Get emails by IDs
pub async fn get_emails(
    session: &JmapSession,
    access_token: &str,
    email_ids: Vec<String>,
) -> Result<Vec<Email>, JmapError> {
    if email_ids.is_empty() {
        return Ok(vec![]);
    }

    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
        ],
        method_calls: vec![MethodCall(
            "Email/get".to_string(),
            json!({
                "accountId": session.account_id,
                "ids": email_ids,
                "properties": [
                    "id",
                    "threadId",
                    "mailboxIds",
                    "from",
                    "to",
                    "subject",
                    "preview",
                    "receivedAt",
                    "size",
                    "keywords",
                    "hasAttachment"
                ]
            }),
            "a".to_string(),
        )],
    };

    let response = jmap_request(session, access_token, request).await?;

    if let Some(method_resp) = response.method_responses.first() {
        if method_resp.0 == "Email/get" {
            let get_response: GetResponse<Email> = serde_json::from_value(method_resp.1.clone())?;
            return Ok(get_response.list);
        }
    }

    Err(JmapError {
        message: "Invalid response from Email/get".to_string(),
    })
}

/// Get threads (as ThreadWithEmails) for a mailbox
pub async fn get_threads_for_mailbox(
    session: &JmapSession,
    access_token: &str,
    mailbox_id: &str,
    limit: u32,
) -> Result<Vec<ThreadWithEmails>, JmapError> {
    // Query email IDs (with collapseThreads = true, returns one email per thread)
    let email_ids = query_emails(session, access_token, mailbox_id, limit).await?;

    // Get emails
    let emails = get_emails(session, access_token, email_ids).await?;

    // Group by thread
    let mut threads_map: HashMap<String, Vec<Email>> = HashMap::new();
    for email in emails {
        if let Some(thread_id) = &email.thread_id {
            threads_map
                .entry(thread_id.clone())
                .or_insert_with(Vec::new)
                .push(email);
        }
    }

    // Convert to ThreadWithEmails
    let mut threads: Vec<ThreadWithEmails> = threads_map
        .into_iter()
        .map(|(thread_id, mut emails)| {
            // Sort emails by receivedAt (most recent first)
            emails.sort_by(|a, b| b.received_at.as_ref().cmp(&a.received_at.as_ref()));

            // Check if any email is unread
            let unread = emails
                .iter()
                .any(|e| !e.keywords.get("$seen").unwrap_or(&false));

            // Check if any email is starred
            let starred = emails
                .iter()
                .any(|e| *e.keywords.get("$flagged").unwrap_or(&false));

            // Check if any email has attachment
            let has_attachment = emails.iter().any(|e| e.has_attachment);

            ThreadWithEmails {
                thread_id,
                emails,
                unread,
                starred,
                has_attachment,
            }
        })
        .collect();

    // Sort threads by most recent email
    threads.sort_by(|a, b| {
        let a_time = a.latest_email().and_then(|e| e.received_at.as_ref());
        let b_time = b.latest_email().and_then(|e| e.received_at.as_ref());
        b_time.cmp(&a_time)
    });

    Ok(threads)
}

/// Get full email content by ID
pub async fn get_email_full(
    session: &JmapSession,
    access_token: &str,
    email_id: &str,
) -> Result<EmailFull, JmapError> {
    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
        ],
        method_calls: vec![MethodCall(
            "Email/get".to_string(),
            json!({
                "accountId": session.account_id,
                "ids": [email_id],
                "properties": [
                    "id",
                    "threadId",
                    "mailboxIds",
                    "from",
                    "to",
                    "cc",
                    "bcc",
                    "subject",
                    "receivedAt",
                    "size",
                    "keywords",
                    "hasAttachment",
                    "bodyValues",
                    "textBody",
                    "htmlBody",
                    "attachments",
                    "messageId",
                    "inReplyTo",
                    "references"
                ],
                "bodyProperties": ["partId", "blobId", "size", "name", "type", "charset"],
                "fetchTextBodyValues": true,
                "fetchHTMLBodyValues": true,
                "maxBodyValueBytes": 1048576
            }),
            "a".to_string(),
        )],
    };

    let response = jmap_request(session, access_token, request).await?;

    if let Some(method_resp) = response.method_responses.first() {
        if method_resp.0 == "Email/get" {
            let get_response: GetResponse<EmailFull> =
                serde_json::from_value(method_resp.1.clone())?;
            return get_response
                .list
                .into_iter()
                .next()
                .ok_or_else(|| JmapError {
                    message: "Email not found".to_string(),
                });
        }
    }

    Err(JmapError {
        message: "Invalid response from Email/get".to_string(),
    })
}

/// Get all full emails in a thread
pub async fn get_thread_emails_full(
    session: &JmapSession,
    access_token: &str,
    thread_id: &str,
) -> Result<Vec<EmailFull>, JmapError> {
    // First, query for email IDs in this thread
    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
        ],
        method_calls: vec![
            MethodCall(
                "Email/query".to_string(),
                json!({
                    "accountId": session.account_id,
                    "filter": {
                        "inThread": thread_id
                    },
                    "sort": [{
                        "property": "receivedAt",
                        "isAscending": true
                    }]
                }),
                "a".to_string(),
            ),
            MethodCall(
                "Email/get".to_string(),
                json!({
                    "accountId": session.account_id,
                    "#ids": {
                        "resultOf": "a",
                        "name": "Email/query",
                        "path": "/ids"
                    },
                    "properties": [
                        "id",
                        "threadId",
                        "mailboxIds",
                        "from",
                        "to",
                        "cc",
                        "bcc",
                        "subject",
                        "receivedAt",
                        "size",
                        "keywords",
                        "hasAttachment",
                        "bodyValues",
                        "textBody",
                        "htmlBody",
                        "attachments",
                        "messageId",
                        "inReplyTo",
                        "references"
                    ],
                    "bodyProperties": ["partId", "blobId", "size", "name", "type", "charset"],
                    "fetchTextBodyValues": true,
                    "fetchHTMLBodyValues": true,
                    "maxBodyValueBytes": 1048576
                }),
                "b".to_string(),
            ),
        ],
    };

    let response = jmap_request(session, access_token, request).await?;

    // Find the Email/get response
    for method_resp in response.method_responses {
        if method_resp.0 == "Email/get" {
            // Log the raw response for debugging
            log::debug!("Email/get response: {:?}", method_resp.1);

            let get_response: GetResponse<EmailFull> =
                serde_json::from_value(method_resp.1.clone()).map_err(|e| {
                    log::error!("Failed to parse Email/get response: {}", e);
                    log::error!(
                        "Raw response: {}",
                        serde_json::to_string_pretty(&method_resp.1).unwrap_or_default()
                    );
                    JmapError {
                        message: format!("JSON parsing error: {}", e),
                    }
                })?;
            return Ok(get_response.list);
        }
    }

    Err(JmapError {
        message: "Invalid response from Email/get".to_string(),
    })
}

/// Mark emails as read by setting the $seen keyword
pub async fn mark_emails_as_read(
    session: &JmapSession,
    access_token: &str,
    email_ids: Vec<String>,
) -> Result<(), super::jmap::JmapError> {
    if email_ids.is_empty() {
        return Ok(());
    }

    // Build the update object for each email
    let mut update = serde_json::Map::new();
    for email_id in &email_ids {
        let mut email_update = serde_json::Map::new();
        let mut keywords = serde_json::Map::new();
        keywords.insert("$seen".to_string(), json!(true));
        email_update.insert("keywords".to_string(), json!(keywords));
        update.insert(email_id.clone(), json!(email_update));
    }

    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
        ],
        method_calls: vec![MethodCall(
            "Email/set".to_string(),
            json!({
                "accountId": session.account_id,
                "update": update
            }),
            "a".to_string(),
        )],
    };

    let response = jmap_request(session, access_token, request).await?;

    // Check for errors in response
    for method_resp in response.method_responses {
        if method_resp.0 == "Email/set" {
            // Check if there were any errors
            if let Some(not_updated) = method_resp.1.get("notUpdated") {
                if !not_updated.is_null()
                    && not_updated.as_object().map_or(false, |o| !o.is_empty())
                {
                    log::warn!("Some emails were not marked as read: {:?}", not_updated);
                }
            }
            return Ok(());
        }
    }

    Err(super::jmap::JmapError {
        message: "Invalid response from Email/set".to_string(),
    })
}

/// Delete an email by ID
pub async fn delete_email(
    session: &JmapSession,
    access_token: &str,
    email_id: &str,
) -> Result<(), JmapError> {
    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
        ],
        method_calls: vec![MethodCall(
            "Email/set".to_string(),
            json!({
                "accountId": session.account_id,
                "destroy": [email_id]
            }),
            "d".to_string(),
        )],
    };

    let response = jmap_request(session, access_token, request).await?;

    // Check for errors
    for method_resp in response.method_responses {
        if method_resp.0 == "Email/set" {
            if let Some(not_destroyed) = method_resp.1.get("notDestroyed") {
                if !not_destroyed.is_null()
                    && not_destroyed.as_object().map_or(false, |o| !o.is_empty())
                {
                    log::error!("Failed to delete email: {:?}", not_destroyed);
                    return Err(JmapError {
                        message: format!("Failed to delete email: {:?}", not_destroyed),
                    });
                }
            }
            return Ok(());
        }
    }

    Err(JmapError {
        message: "Invalid response from Email/set".to_string(),
    })
}

/// Save email as draft
pub async fn save_draft(
    session: &JmapSession,
    access_token: &str,
    identity: &crate::models::jmap::Identity,
    drafts_mailbox_id: Option<String>,
    to: Vec<crate::models::jmap::EmailAddress>,
    cc: Vec<crate::models::jmap::EmailAddress>,
    bcc: Vec<crate::models::jmap::EmailAddress>,
    subject: String,
    body_html: String,
) -> Result<String, JmapError> {
    use crate::models::jmap::EmailAddress;

    let from = vec![EmailAddress {
        name: identity.name.clone(),
        email: identity.email.clone(),
    }];

    // Create email draft
    let email_create_id = "draft1";

    // Build email object
    let mut email_obj = serde_json::Map::new();

    // Use Drafts mailbox if available, otherwise return error
    let mailbox_id = drafts_mailbox_id.ok_or_else(|| JmapError {
        message: "No Drafts mailbox found".to_string(),
    })?;
    let mailbox_ids = json!({
        mailbox_id: true
    });
    email_obj.insert("mailboxIds".to_string(), mailbox_ids);

    // Set from
    email_obj.insert("from".to_string(), serde_json::to_value(&from)?);

    // Set recipients
    if !to.is_empty() {
        email_obj.insert("to".to_string(), serde_json::to_value(&to)?);
    }
    if !cc.is_empty() {
        email_obj.insert("cc".to_string(), serde_json::to_value(&cc)?);
    }
    if !bcc.is_empty() {
        email_obj.insert("bcc".to_string(), serde_json::to_value(&bcc)?);
    }

    // Set subject
    email_obj.insert("subject".to_string(), json!(subject));

    // Mark as draft
    email_obj.insert("keywords".to_string(), json!({"$draft": true}));

    // Create HTML body part
    email_obj.insert(
        "bodyValues".to_string(),
        json!({
            "body1": {
                "value": body_html,
                "isTruncated": false,
                "isEncodingProblem": false
            }
        }),
    );

    email_obj.insert(
        "htmlBody".to_string(),
        json!([{
            "partId": "body1",
            "type": "text/html"
        }]),
    );

    // Create Email as draft
    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
        ],
        method_calls: vec![MethodCall(
            "Email/set".to_string(),
            json!({
                "accountId": session.account_id,
                "create": {
                    email_create_id: email_obj
                }
            }),
            "e".to_string(),
        )],
    };

    let response = jmap_request(session, access_token, request).await?;

    // Check for errors and get draft ID
    for method_resp in response.method_responses {
        if method_resp.0 == "Email/set" {
            if let Some(not_created) = method_resp.1.get("notCreated") {
                if !not_created.is_null() {
                    log::error!("Failed to create draft: {:?}", not_created);
                    return Err(JmapError {
                        message: format!("Failed to create draft: {:?}", not_created),
                    });
                }
            }

            // Get created draft ID
            if let Some(created) = method_resp.1.get("created") {
                if let Some(draft_obj) = created.get(email_create_id) {
                    if let Some(draft_id) = draft_obj.get("id").and_then(|v| v.as_str()) {
                        return Ok(draft_id.to_string());
                    }
                }
            }
        }
    }

    Err(JmapError {
        message: "Failed to get draft ID from response".to_string(),
    })
}

/// Send an email via JMAP Email/set and EmailSubmission/set
/// If draft_id_to_delete is provided, it will be deleted after successful submission
pub async fn send_email(
    session: &JmapSession,
    access_token: &str,
    identity: &crate::models::jmap::Identity,
    sent_mailbox_id: Option<String>,
    draft_id_to_delete: Option<String>,
    to: Vec<crate::models::jmap::EmailAddress>,
    cc: Vec<crate::models::jmap::EmailAddress>,
    bcc: Vec<crate::models::jmap::EmailAddress>,
    subject: String,
    body_html: String,
    reply_headers: Option<crate::contexts::compose_context::ReplyHeaders>,
) -> Result<(), JmapError> {
    use crate::models::jmap::EmailAddress;

    // Use identity for from address
    let from = vec![EmailAddress {
        name: identity.name.clone(),
        email: identity.email.clone(),
    }];

    // Create email draft
    let email_create_id = "draft1";

    // Build email object
    let mut email_obj = serde_json::Map::new();

    // Use Sent mailbox if available, otherwise return error
    let mailbox_id = sent_mailbox_id.ok_or_else(|| JmapError {
        message: "No Sent mailbox found".to_string(),
    })?;
    let mailbox_ids = json!({
        mailbox_id: true
    });
    email_obj.insert("mailboxIds".to_string(), mailbox_ids);

    // Set from
    email_obj.insert("from".to_string(), serde_json::to_value(&from)?);

    // Set to
    if !to.is_empty() {
        email_obj.insert("to".to_string(), serde_json::to_value(&to)?);
    }

    // Set cc
    if !cc.is_empty() {
        email_obj.insert("cc".to_string(), serde_json::to_value(&cc)?);
    }

    // Set bcc
    if !bcc.is_empty() {
        email_obj.insert("bcc".to_string(), serde_json::to_value(&bcc)?);
    }

    // Set subject
    email_obj.insert("subject".to_string(), json!(subject));

    // Set reply headers if replying to an email
    if let Some(headers) = reply_headers {
        if let Some(in_reply_to) = headers.in_reply_to {
            email_obj.insert("inReplyTo".to_string(), json!([in_reply_to]));
        }
        if let Some(references) = headers.references {
            email_obj.insert("references".to_string(), json!(references));
        }
    }

    // Set body
    email_obj.insert("keywords".to_string(), json!({"$draft": true}));

    // Create HTML body part
    email_obj.insert(
        "bodyValues".to_string(),
        json!({
            "body1": {
                "value": body_html,
                "isTruncated": false,
                "isEncodingProblem": false
            }
        }),
    );

    email_obj.insert(
        "htmlBody".to_string(),
        json!([{
            "partId": "body1",
            "type": "text/html"
        }]),
    );

    // Create Email and submit for sending in one request
    let request = JmapRequest {
        using: vec![
            "urn:ietf:params:jmap:core".to_string(),
            "urn:ietf:params:jmap:mail".to_string(),
            "urn:ietf:params:jmap:submission".to_string(),
        ],
        method_calls: vec![
            // Create email
            MethodCall(
                "Email/set".to_string(),
                json!({
                    "accountId": session.account_id,
                    "create": {
                        email_create_id: email_obj
                    }
                }),
                "e".to_string(),
            ),
            // Submit email for sending
            MethodCall(
                "EmailSubmission/set".to_string(),
                json!({
                    "accountId": session.account_id,
                    "create": {
                        "submission1": {
                            "emailId": format!("#{}",email_create_id),
                            "identityId": identity.id
                        }
                    },
                    "onSuccessUpdateEmail": {
                        format!("#{}", email_create_id): {
                            "keywords/$draft": json!(null)
                        }
                    }
                }),
                "s".to_string(),
            ),
        ],
    };

    let response = jmap_request(session, access_token, request).await?;

    // Check for errors
    for method_resp in response.method_responses {
        if method_resp.0 == "Email/set" {
            if let Some(not_created) = method_resp.1.get("notCreated") {
                if !not_created.is_null() {
                    log::error!("Failed to create email: {:?}", not_created);
                    return Err(JmapError {
                        message: format!("Failed to create email: {:?}", not_created),
                    });
                }
            }
        }

        if method_resp.0 == "EmailSubmission/set" {
            if let Some(not_created) = method_resp.1.get("notCreated") {
                if !not_created.is_null() {
                    log::error!("Failed to submit email: {:?}", not_created);
                    return Err(JmapError {
                        message: format!("Failed to submit email: {:?}", not_created),
                    });
                }
            }
        }
    }

    // Delete the draft after successful send if provided
    if let Some(draft_id) = draft_id_to_delete {
        log::info!("Deleting draft after send: {}", draft_id);
        if let Err(e) = delete_email(session, access_token, &draft_id).await {
            log::error!("Failed to delete draft after send: {}", e);
            // Don't fail the send operation if draft deletion fails
        }
    }

    Ok(())
}
