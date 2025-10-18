use leptos::prelude::*;

/// Search bar component for email search
#[component]
pub fn SearchBar() -> impl IntoView {
    let (search_query, set_search_query) = signal(String::new());

    let on_search = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        // TODO: Implement search functionality
        log::info!("Search query: {}", search_query.get());
    };

    view! {
        <form class="search-bar" on:submit=on_search>
            <button type="button" class="search-icon" aria-label="Search">
                <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <circle cx="11" cy="11" r="8"></circle>
                    <path d="m21 21-4.35-4.35"></path>
                </svg>
            </button>
            <input
                type="text"
                placeholder="Search mail"
                class="search-input"
                prop:value=search_query
                on:input=move |ev| {
                    set_search_query.set(event_target_value(&ev));
                }
            />
        </form>
    }
}
