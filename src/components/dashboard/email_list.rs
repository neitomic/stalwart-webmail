use leptos::prelude::*;

use super::email_list_item::{Email, EmailListItem};

/// Mock email data for initial UI
fn get_mock_emails() -> Vec<Email> {
    vec![
        Email {
            id: 1,
            sender: "John Doe".to_string(),
            subject: "Meeting tomorrow".to_string(),
            preview: "Hi, just wanted to confirm our meeting at 2pm tomorrow. Please bring the documents.".to_string(),
            timestamp: "2:15 PM".to_string(),
            unread: true,
            starred: false,
            has_attachment: true,
        },
        Email {
            id: 2,
            sender: "Jane Smith".to_string(),
            subject: "Project update".to_string(),
            preview: "The latest project status report is attached. We're on track for the deadline.".to_string(),
            timestamp: "11:30 AM".to_string(),
            unread: true,
            starred: true,
            has_attachment: true,
        },
        Email {
            id: 3,
            sender: "Support Team".to_string(),
            subject: "Your ticket has been resolved".to_string(),
            preview: "Good news! Your support ticket #12345 has been resolved. Please let us know if you need further assistance.".to_string(),
            timestamp: "10:05 AM".to_string(),
            unread: true,
            starred: false,
            has_attachment: false,
        },
        Email {
            id: 4,
            sender: "Newsletter".to_string(),
            subject: "Weekly digest".to_string(),
            preview: "Here's what happened this week in tech news...".to_string(),
            timestamp: "Yesterday".to_string(),
            unread: false,
            starred: false,
            has_attachment: false,
        },
        Email {
            id: 5,
            sender: "Alice Johnson".to_string(),
            subject: "Re: Budget proposal".to_string(),
            preview: "I've reviewed the budget proposal and have a few suggestions for improvements.".to_string(),
            timestamp: "Yesterday".to_string(),
            unread: false,
            starred: true,
            has_attachment: false,
        },
        Email {
            id: 6,
            sender: "Bob Williams".to_string(),
            subject: "Team lunch next week".to_string(),
            preview: "Let's schedule a team lunch for next Friday. Any preferences for the restaurant?".to_string(),
            timestamp: "Dec 10".to_string(),
            unread: false,
            starred: false,
            has_attachment: false,
        },
        Email {
            id: 7,
            sender: "HR Department".to_string(),
            subject: "Holiday schedule".to_string(),
            preview: "Please find attached the holiday schedule for the upcoming year.".to_string(),
            timestamp: "Dec 8".to_string(),
            unread: false,
            starred: false,
            has_attachment: true,
        },
    ]
}

/// Email list component displaying all emails
#[component]
pub fn EmailList() -> impl IntoView {
    let emails = get_mock_emails();
    let (select_all, set_select_all) = signal(false);

    let toggle_select_all = move |_| {
        set_select_all.update(|sel| *sel = !*sel);
        log::info!("Select all toggled: {}", select_all.get());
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
                        "1-" {emails.len()} " of " {emails.len()}
                    </span>
                    <button class="toolbar-button" aria-label="Refresh">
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
                {emails
                    .into_iter()
                    .map(|email| {
                        view! { <EmailListItem email=email selected=select_all.get() /> }
                    })
                    .collect_view()}

            </div>
        </div>
    }
}
