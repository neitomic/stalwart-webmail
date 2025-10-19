use leptos::prelude::*;

use crate::contexts::compose_context::{ComposeContext, ComposeMode};
use crate::models::jmap::EmailFull;
use crate::utils::{date_formatter, html_sanitizer};

/// Single email message in thread detail view
#[component]
pub fn EmailMessage(
    /// Full email data
    email: EmailFull,
    /// Whether this is the latest message (auto-expand)
    #[prop(default = false)]
    is_latest: bool,
) -> impl IntoView {
    let (is_expanded, set_is_expanded) = signal(is_latest);

    let toggle_expanded = move |_| {
        set_is_expanded.update(|expanded| *expanded = !*expanded);
    };

    // Extract email data
    let from = email
        .from
        .first()
        .map(|addr| addr.name.clone().unwrap_or_else(|| addr.email.clone()))
        .unwrap_or_else(|| "Unknown".to_string());

    let from_email = email
        .from
        .first()
        .map(|addr| addr.email.clone())
        .unwrap_or_default();

    let to_list = email
        .to
        .iter()
        .map(|addr| addr.name.clone().unwrap_or_else(|| addr.email.clone()))
        .collect::<Vec<_>>()
        .join(", ");

    let cc_list = if !email.cc.is_empty() {
        Some(
            email
                .cc
                .iter()
                .map(|addr| addr.name.clone().unwrap_or_else(|| addr.email.clone()))
                .collect::<Vec<_>>()
                .join(", "),
        )
    } else {
        None
    };

    let subject = email
        .subject
        .clone()
        .unwrap_or_else(|| "(No subject)".to_string());
    let timestamp = email
        .received_at
        .as_ref()
        .map(|t| date_formatter::format_full_date(t))
        .unwrap_or_default();

    // Get body content (prefer HTML, fallback to text)
    let body_html = email.get_html_body();
    let body_text = email.get_text_body();

    let attachments = email.get_attachments();

    // Clone values that will be moved into closures
    let to_list_clone = to_list.clone();
    let cc_list_clone = cc_list.clone();
    let body_html_clone = body_html.clone();
    let body_text_clone = body_text.clone();
    let attachments_clone = attachments.clone();

    view! {
        <div class="email-message" class:expanded=move || is_expanded.get()>
            <div class="email-message-header" on:click=toggle_expanded>
                <div class="email-sender">
                    <div class="sender-avatar">
                        {from.chars().next().unwrap_or('?').to_uppercase().to_string()}
                    </div>
                    <div class="sender-info">
                        <div class="sender-name">{from}</div>
                        <div class="sender-email">{from_email}</div>
                    </div>
                </div>
                <div class="email-timestamp">{timestamp}</div>
                <button class="expand-button" aria-label="Expand/Collapse">
                    <svg
                        width="20"
                        height="20"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                    >
                        <polyline points="6 9 12 15 18 9"></polyline>
                    </svg>
                </button>
            </div>

            {move || {
                if is_expanded.get() {
                    view! {
                        <div class="email-message-body">
                            <div class="email-meta">
                                <div class="meta-row">
                                    <span class="meta-label">"To: "</span>
                                    <span class="meta-value">{to_list_clone.clone()}</span>
                                </div>
                                {cc_list_clone
                                    .clone()
                                    .map(|cc| {
                                        view! {
                                            <div class="meta-row">
                                                <span class="meta-label">"CC: "</span>
                                                <span class="meta-value">{cc}</span>
                                            </div>
                                        }
                                    })}

                            </div>

                            <div class="email-content">
                                {if let Some(html) = body_html_clone.clone() {
                                    let sanitized = html_sanitizer::sanitize_html(&html);
                                    view! {
                                        <div
                                            class="email-html-content"
                                            inner_html=sanitized
                                        ></div>
                                    }
                                        .into_any()
                                } else if let Some(text) = body_text_clone.clone() {
                                    view! {
                                        <div class="email-text-content">
                                            <pre>{text}</pre>
                                        </div>
                                    }
                                        .into_any()
                                } else {
                                    view! { <div class="email-no-content">"(No content)"</div> }
                                        .into_any()
                                }}

                            </div>

                            {if !attachments_clone.is_empty() {
                                view! {
                                    <div class="email-attachments">
                                        <div class="attachments-header">
                                            <svg
                                                width="16"
                                                height="16"
                                                viewBox="0 0 24 24"
                                                fill="none"
                                                stroke="currentColor"
                                            >
                                                <path d="M21.44 11.05l-9.19 9.19a6 6 0 0 1-8.49-8.49l9.19-9.19a4 4 0 0 1 5.66 5.66l-9.2 9.19a2 2 0 0 1-2.83-2.83l8.49-8.48"></path>
                                            </svg>
                                            <span>{attachments_clone.len()} " attachment(s)"</span>
                                        </div>
                                        <div class="attachments-list">
                                            {attachments_clone
                                                .clone()
                                                .into_iter()
                                                .map(|att| {
                                                    view! {
                                                        <div class="attachment-item">
                                                            <span class="attachment-name">{att.name}</span>
                                                            <span class="attachment-size">
                                                                {format_bytes(att.size)}
                                                            </span>
                                                        </div>
                                                    }
                                                })
                                                .collect_view()}

                                        </div>
                                    </div>
                                }
                                    .into_any()
                            } else {
                                view! {}.into_any()
                            }}

                            <div class="email-actions">
                                <button
                                    class="email-action-button"
                                    on:click={
                                        let email_clone = email.clone();
                                        move |_| {
                                            let compose_ctx = expect_context::<ComposeContext>();
                                            compose_ctx.open(ComposeMode::Reply(email_clone.clone()));
                                        }
                                    }
                                    title="Reply"
                                >
                                    <svg
                                        width="16"
                                        height="16"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="2"
                                    >
                                        <path d="M9 17l-5-5 5-5M4 12h16"></path>
                                    </svg>
                                    "Reply"
                                </button>
                                <button
                                    class="email-action-button"
                                    on:click={
                                        let email_clone = email.clone();
                                        move |_| {
                                            let compose_ctx = expect_context::<ComposeContext>();
                                            compose_ctx.open(ComposeMode::ReplyAll(email_clone.clone()));
                                        }
                                    }
                                    title="Reply All"
                                >
                                    <svg
                                        width="16"
                                        height="16"
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="2"
                                    >
                                        <path d="M13 17l5-5-5-5M6 17l5-5-5-5M11 12h11"></path>
                                    </svg>
                                    "Reply All"
                                </button>
                            </div>

                        </div>
                    }
                        .into_any()
                } else {
                    view! {}.into_any()
                }
            }}

        </div>
    }
}

/// Format bytes to human-readable size
fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} bytes", bytes)
    }
}
