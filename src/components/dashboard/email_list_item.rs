use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::contexts::auth_context::use_auth;
use crate::contexts::compose_context::{ComposeContext, ComposeMode};
use crate::contexts::email_context::use_email_context;
use crate::models::jmap::ThreadWithEmails;

/// Format timestamp for display (simple formatter)
fn format_timestamp(timestamp: &str) -> String {
    // For now, just take the first 10 chars if it's an ISO date
    // TODO: Implement proper date formatting with chrono
    if timestamp.len() >= 10 {
        // Extract date part from ISO timestamp
        if let Some(date_part) = timestamp.get(0..10) {
            return date_part.to_string();
        }
    }
    timestamp.to_string()
}

/// Single email list item component (displays a thread)
#[component]
pub fn EmailListItem(
    /// Thread data to display
    thread: ThreadWithEmails,
    /// Whether this email is selected
    #[prop(default = false)]
    selected: bool,
) -> impl IntoView {
    let (is_starred, set_is_starred) = signal(thread.starred);
    let (is_selected, set_is_selected) = signal(selected);

    let thread_id = thread.thread_id.clone();
    let thread_id_for_star = thread_id.clone();

    let toggle_star = move |ev: web_sys::MouseEvent| {
        ev.stop_propagation();
        set_is_starred.update(|starred| *starred = !*starred);
        log::info!("Toggled star for thread: {}", thread_id_for_star);
        // TODO: Update star status on server
    };

    let thread_id_for_select = thread_id.clone();
    let toggle_select = move |_| {
        set_is_selected.update(|sel| *sel = !*sel);
        log::info!("Toggled selection for thread: {}", thread_id_for_select);
    };

    let email_ctx = use_email_context();
    let auth = use_auth();
    let compose_ctx = expect_context::<ComposeContext>();

    // Check if this is a draft email
    let is_draft = thread
        .emails
        .first()
        .map(|e| e.keywords.get("$draft").copied().unwrap_or(false))
        .unwrap_or(false);

    let on_click = {
        let thread_id = thread_id.clone();
        move |_| {
            log::info!("Clicked thread: {}", thread_id);

            if is_draft {
                // Open compose editor for draft
                log::info!("Opening draft in compose editor");
                let thread_id = thread_id.clone();
                if let Some(access_token) = auth.access_token.get() {
                    spawn_local(async move {
                        // Load full email data for the draft
                        if let Some(session) = email_ctx.session.get() {
                            match crate::services::jmap::get_thread_emails_full(
                                &session,
                                &access_token,
                                &thread_id,
                            )
                            .await
                            {
                                Ok(emails) => {
                                    if let Some(draft_email) = emails.first() {
                                        compose_ctx.open(ComposeMode::Draft(draft_email.clone()));
                                    }
                                }
                                Err(e) => {
                                    log::error!("Failed to load draft email: {}", e);
                                }
                            }
                        }
                    });
                }
            } else {
                // Regular email - open thread detail
                let thread_id = thread_id.clone();
                if let Some(access_token) = auth.access_token.get() {
                    spawn_local(async move {
                        email_ctx.select_thread(thread_id, access_token).await;
                    });
                }
            }
        }
    };

    let sender = thread.sender();
    let subject = thread.subject();
    let preview = thread.preview();
    let timestamp = format_timestamp(&thread.timestamp());
    let unread = thread.unread;
    let has_attachment = thread.has_attachment;

    // Drafts should not show unread indicator
    let show_unread = unread && !is_draft;

    view! {
        <div
            class="email-list-item"
            class:unread=show_unread
            class:selected=move || is_selected.get()
            on:click=on_click
        >
            <div class="email-checkbox">
                <input
                    type="checkbox"
                    checked=move || is_selected.get()
                    on:click=move |ev: web_sys::MouseEvent| ev.stop_propagation()
                    on:change=toggle_select
                />
            </div>

            <button
                class="email-star"
                class:starred=move || is_starred.get()
                on:click=toggle_star
                aria-label="Star email"
            >
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"></polygon>
                </svg>
            </button>

            <div class="email-sender">{sender}</div>

            <div class="email-content">
                {is_draft
                    .then(|| {
                        view! {
                            <span class="draft-badge">Draft</span>
                        }
                    })}
                <span class="email-subject">{subject}</span>
                <span class="email-preview">" - " {preview}</span>
            </div>

            {has_attachment
                .then(|| {
                    view! {
                        <div class="email-attachment" title="Has attachment">
                            <svg
                                width="16"
                                height="16"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                            >
                                <path d="M21.44 11.05l-9.19 9.19a6 6 0 0 1-8.49-8.49l9.19-9.19a4 4 0 0 1 5.66 5.66l-9.2 9.19a2 2 0 0 1-2.83-2.83l8.49-8.48"></path>
                            </svg>
                        </div>
                    }
                })}

            <div class="email-timestamp">{timestamp}</div>
        </div>
    }
}
