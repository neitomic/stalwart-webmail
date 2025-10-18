use leptos::prelude::*;
use leptos::task::spawn_local;

use super::email_message::EmailMessage;
use crate::contexts::auth_context::use_auth;
use crate::contexts::email_context::use_email_context;

/// Thread detail view showing full email conversation
#[component]
pub fn ThreadDetail() -> impl IntoView {
    let email_ctx = use_email_context();
    let auth = use_auth();

    let handle_close = move |_| {
        if let Some(access_token) = auth.access_token.get() {
            spawn_local(async move {
                email_ctx.close_thread_detail(access_token).await;
            });
        } else {
            email_ctx.set_selected_thread_id.set(None);
            email_ctx.set_selected_thread_emails.set(Vec::new());
        }
    };

    view! {
        <div class="thread-detail-container">
            {move || {
                if email_ctx.loading_thread.get() {
                    view! {
                        <div class="thread-detail-loading">
                            <p>"Loading email..."</p>
                        </div>
                    }
                        .into_any()
                } else {
                    let emails = email_ctx.selected_thread_emails.get();
                    if emails.is_empty() {
                        view! {
                            <div class="thread-detail-empty">
                                <p>"No email selected"</p>
                            </div>
                        }
                            .into_any()
                    } else {
                        let subject = emails
                            .first()
                            .and_then(|e| e.subject.clone())
                            .unwrap_or_else(|| "(No subject)".to_string());
                        let email_count = emails.len();
                        view! {
                            <div class="thread-detail">
                                <div class="thread-detail-header">
                                    <button
                                        class="thread-back-button"
                                        on:click=handle_close
                                        aria-label="Back to list"
                                    >
                                        <svg
                                            width="20"
                                            height="20"
                                            viewBox="0 0 24 24"
                                            fill="none"
                                            stroke="currentColor"
                                        >
                                            <line x1="19" y1="12" x2="5" y2="12"></line>
                                            <polyline points="12 19 5 12 12 5"></polyline>
                                        </svg>
                                    </button>
                                    <div class="thread-subject">{subject}</div>
                                    <div class="thread-actions">
                                        // Additional actions can go here (archive, delete, etc.)
                                    </div>
                                </div>

                                <div class="thread-messages">
                                    {emails
                                        .into_iter()
                                        .enumerate()
                                        .map(|(idx, email)| {
                                            let is_latest = idx == email_count - 1;
                                            view! { <EmailMessage email=email is_latest=is_latest /> }
                                        })
                                        .collect_view()}

                                </div>
                            </div>
                        }
                            .into_any()
                    }
                }
            }}

        </div>
    }
}
