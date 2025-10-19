use leptos::prelude::*;
use leptos::task::spawn_local;

use super::compose_button::ComposeButton;
use crate::contexts::auth_context::use_auth;
use crate::contexts::email_context::use_email_context;

/// Left sidebar with navigation
#[component]
pub fn Sidebar() -> impl IntoView {
    let email_ctx = use_email_context();
    let auth = use_auth();

    // Handler for switching mailboxes
    let handle_mailbox_click = move |mailbox_id: String| {
        if let Some(access_token) = auth.access_token.get() {
            spawn_local(async move {
                email_ctx.switch_mailbox(mailbox_id, access_token).await;
            });
        }
    };

    view! {
        <aside class="dashboard-sidebar">
            <div class="sidebar-compose">
                <ComposeButton />
            </div>

            <nav class="sidebar-nav">
                {move || {
                    email_ctx
                        .mailboxes
                        .get()
                        .into_iter()
                        .map(|mailbox| {
                            let mailbox_id = mailbox.id.clone();
                            let mailbox_id_for_active = mailbox_id.clone();
                            let mailbox_id_for_click = mailbox_id.clone();
                            let mailbox_name = mailbox.name.clone();
                            let unread_count = mailbox.unread_emails;
                            let role = mailbox.role.clone();
                            let is_active = move || {
                                email_ctx.current_mailbox_id.get() == Some(mailbox_id_for_active.clone())
                            };
                            let handle_click = handle_mailbox_click.clone();
                            view! {
                                <button
                                    class="nav-item"
                                    class:active=is_active
                                    on:click=move |_| {
                                        handle_click(mailbox_id_for_click.clone());
                                    }
                                >

                                    <span class="nav-icon">{get_icon_for_role(role.as_deref())}</span>
                                    <span class="nav-label">{mailbox_name}</span>
                                    {
                                        // Don't show unread count for drafts mailbox
                                        if unread_count > 0 && role.as_deref() != Some("drafts") {
                                            view! { <span class="nav-count">{unread_count}</span> }.into_any()
                                        } else {
                                            view! {}.into_any()
                                        }
                                    }

                                </button>
                            }
                        })
                        .collect_view()
                }}

            </nav>
        </aside>
    }
}

/// Helper function to get icon SVG based on mailbox role
fn get_icon_for_role(role: Option<&str>) -> impl IntoView {
    let icon_name = match role {
        Some("inbox") => "inbox",
        Some("sent") => "send",
        Some("drafts") => "file",
        Some("trash") => "trash",
        Some("junk") | Some("spam") => "alert",
        Some("archive") => "archive",
        _ => "folder",
    };
    get_icon_svg(icon_name)
}

/// Helper function to get icon SVG based on name
fn get_icon_svg(icon_name: &str) -> impl IntoView {
    match icon_name {
        "inbox" => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <polyline points="22 12 16 12 14 15 10 15 8 12 2 12"></polyline>
                    <path d="M5.45 5.11L2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"></path>
                </svg>
            }
                .into_any()
        }
        "star" => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"></polygon>
                </svg>
            }
                .into_any()
        }
        "clock" => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <circle cx="12" cy="12" r="10"></circle>
                    <polyline points="12 6 12 12 16 14"></polyline>
                </svg>
            }
                .into_any()
        }
        "send" => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <line x1="22" y1="2" x2="11" y2="13"></line>
                    <polygon points="22 2 15 22 11 13 2 9 22 2"></polygon>
                </svg>
            }
                .into_any()
        }
        "file" => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <path d="M13 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"></path>
                    <polyline points="13 2 13 9 20 9"></polyline>
                </svg>
            }
                .into_any()
        }
        "alert" => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <circle cx="12" cy="12" r="10"></circle>
                    <line x1="12" y1="8" x2="12" y2="12"></line>
                    <line x1="12" y1="16" x2="12.01" y2="16"></line>
                </svg>
            }
                .into_any()
        }
        "trash" => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <polyline points="3 6 5 6 21 6"></polyline>
                    <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"></path>
                </svg>
            }
                .into_any()
        }
        "archive" => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <polyline points="21 8 21 21 3 21 3 8"></polyline>
                    <rect x="1" y="3" width="22" height="5"></rect>
                    <line x1="10" y1="12" x2="14" y2="12"></line>
                </svg>
            }
                .into_any()
        }
        "folder" | _ => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"></path>
                </svg>
            }
                .into_any()
        }
    }
}
