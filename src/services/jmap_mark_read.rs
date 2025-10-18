use crate::models::jmap::*;
use crate::services::jmap::jmap_request;
use serde_json::json;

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
