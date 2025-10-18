use leptos::prelude::*;

use super::compose_button::ComposeButton;

/// Navigation item data structure
#[derive(Clone)]
struct NavItem {
    label: &'static str,
    icon: &'static str,
    count: Option<i32>,
    active: bool,
}

/// Left sidebar with navigation
#[component]
pub fn Sidebar() -> impl IntoView {
    let (active_item, set_active_item) = signal("Inbox");

    // Navigation items
    let nav_items = vec![
        NavItem {
            label: "Inbox",
            icon: "inbox",
            count: Some(3),
            active: true,
        },
        NavItem {
            label: "Starred",
            icon: "star",
            count: None,
            active: false,
        },
        NavItem {
            label: "Snoozed",
            icon: "clock",
            count: None,
            active: false,
        },
        NavItem {
            label: "Sent",
            icon: "send",
            count: None,
            active: false,
        },
        NavItem {
            label: "Drafts",
            icon: "file",
            count: Some(2),
            active: false,
        },
        NavItem {
            label: "Spam",
            icon: "alert",
            count: None,
            active: false,
        },
        NavItem {
            label: "Trash",
            icon: "trash",
            count: None,
            active: false,
        },
    ];

    view! {
        <aside class="dashboard-sidebar">
            <div class="sidebar-compose">
                <ComposeButton />
            </div>

            <nav class="sidebar-nav">
                {nav_items
                    .into_iter()
                    .map(|item| {
                        let label = item.label;
                        let is_active = move || active_item.get() == label;
                        view! {
                            <button
                                class="nav-item"
                                class:active=is_active
                                on:click=move |_| set_active_item.set(label)
                            >
                                <span class="nav-icon">{get_icon_svg(item.icon)}</span>
                                <span class="nav-label">{item.label}</span>
                                {item
                                    .count
                                    .map(|count| {
                                        view! { <span class="nav-count">{count}</span> }
                                    })}

                            </button>
                        }
                    })
                    .collect_view()}

            </nav>
        </aside>
    }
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
        _ => {
            view! {
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <circle cx="12" cy="12" r="10"></circle>
                </svg>
            }
                .into_any()
        }
    }
}
