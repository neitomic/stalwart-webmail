use leptos::prelude::*;

/// Email data structure
#[derive(Clone, Debug)]
pub struct Email {
    pub id: u32,
    pub sender: String,
    pub subject: String,
    pub preview: String,
    pub timestamp: String,
    pub unread: bool,
    pub starred: bool,
    pub has_attachment: bool,
}

/// Single email list item component
#[component]
pub fn EmailListItem(
    /// Email data to display
    email: Email,
    /// Whether this email is selected
    #[prop(default = false)]
    selected: bool,
) -> impl IntoView {
    let (is_starred, set_is_starred) = signal(email.starred);
    let (is_selected, set_is_selected) = signal(selected);

    let toggle_star = move |ev: web_sys::MouseEvent| {
        ev.stop_propagation();
        set_is_starred.update(|starred| *starred = !*starred);
        log::info!("Toggled star for email: {}", email.id);
    };

    let toggle_select = move |_| {
        set_is_selected.update(|sel| *sel = !*sel);
        log::info!("Toggled selection for email: {}", email.id);
    };

    let on_click = move |_| {
        // TODO: Open email detail view
        log::info!("Clicked email: {}", email.id);
    };

    view! {
        <div
            class="email-list-item"
            class:unread=email.unread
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

            <div class="email-sender">{email.sender.clone()}</div>

            <div class="email-content">
                <span class="email-subject">{email.subject.clone()}</span>
                <span class="email-preview">" - " {email.preview.clone()}</span>
            </div>

            {email
                .has_attachment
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

            <div class="email-timestamp">{email.timestamp.clone()}</div>
        </div>
    }
}
