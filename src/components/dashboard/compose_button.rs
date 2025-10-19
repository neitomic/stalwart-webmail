use crate::contexts::compose_context::{ComposeContext, ComposeMode};
use leptos::prelude::*;

/// Compose button for creating new emails
#[component]
pub fn ComposeButton() -> impl IntoView {
    let compose_ctx = expect_context::<ComposeContext>();

    let on_compose = move |_| {
        compose_ctx.open(ComposeMode::New);
    };

    view! {
        <button class="compose-button" on:click=on_compose>
            <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
                <path d="M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6v2z"></path>
            </svg>
            <span>"Compose"</span>
        </button>
    }
}
