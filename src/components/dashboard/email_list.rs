use leptos::prelude::*;
use leptos::task::spawn_local;

use super::email_list_item::EmailListItem;
use crate::contexts::auth_context::use_auth;
use crate::contexts::email_context::use_email_context;

/// Email list component displaying all emails
#[component]
pub fn EmailList() -> impl IntoView {
    let email_ctx = use_email_context();
    let auth = use_auth();
    let (select_all, set_select_all) = signal(false);

    let toggle_select_all = move |_| {
        set_select_all.update(|sel| *sel = !*sel);
        log::info!("Select all toggled: {}", select_all.get());
    };

    let handle_refresh = move |_| {
        if let Some(access_token) = auth.access_token.get() {
            spawn_local(async move {
                email_ctx.refresh(access_token).await;
            });
        }
    };

    view! {
        <div class="email-list-container">
            <div class="email-list-toolbar">
                <div class="toolbar-left">
                    <input
                        type="checkbox"
                        checked=move || select_all.get()
                        on:change=toggle_select_all
                        aria-label="Select all"
                    />
                    <button class="toolbar-button" aria-label="Archive">
                        <svg
                            width="18"
                            height="18"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                        >
                            <polyline points="21 8 21 21 3 21 3 8"></polyline>
                            <rect x="1" y="3" width="22" height="5"></rect>
                            <line x1="10" y1="12" x2="14" y2="12"></line>
                        </svg>
                    </button>
                    <button class="toolbar-button" aria-label="Delete">
                        <svg
                            width="18"
                            height="18"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                        >
                            <polyline points="3 6 5 6 21 6"></polyline>
                            <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"></path>
                        </svg>
                    </button>
                    <button class="toolbar-button" aria-label="Mark as read">
                        <svg
                            width="18"
                            height="18"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                        >
                            <path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z"></path>
                            <polyline points="22,6 12,13 2,6"></polyline>
                        </svg>
                    </button>
                </div>

                <div class="toolbar-right">
                    <span class="email-count">
                        {move || {
                            let thread_count = email_ctx.threads.get().len();
                            if thread_count > 0 {
                                format!("1-{} of {}", thread_count, thread_count)
                            } else {
                                "0 of 0".to_string()
                            }
                        }}

                    </span>
                    <button class="toolbar-button" aria-label="Refresh" on:click=handle_refresh>
                        <svg
                            width="18"
                            height="18"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                        >
                            <polyline points="23 4 23 10 17 10"></polyline>
                            <polyline points="1 20 1 14 7 14"></polyline>
                            <path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"></path>
                        </svg>
                    </button>
                </div>
            </div>

            <div class="email-list">
                {move || {
                    if email_ctx.loading.get() {
                        view! {
                            <div class="email-list-loading">
                                <p>"Loading emails..."</p>
                            </div>
                        }
                            .into_any()
                    } else if let Some(error) = email_ctx.error.get() {
                        view! {
                            <div class="email-list-error">
                                <p>"Error: " {error}</p>
                            </div>
                        }
                            .into_any()
                    } else {
                        let threads = email_ctx.threads.get();
                        if threads.is_empty() {
                            view! {
                                <div class="email-list-empty">
                                    <p>"No emails in this mailbox"</p>
                                </div>
                            }
                                .into_any()
                        } else {
                            threads
                                .into_iter()
                                .map(|thread| {
                                    view! {
                                        <EmailListItem thread=thread selected=select_all.get() />
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }
                }}

            </div>
        </div>
    }
}
