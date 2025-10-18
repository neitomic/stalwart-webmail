use crate::contexts::auth_context::use_auth;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

/// User menu component with profile and logout
#[component]
pub fn UserMenu() -> impl IntoView {
    let (is_open, set_is_open) = signal(false);
    let auth = use_auth();
    let navigate = use_navigate();
    let navigate = StoredValue::new(navigate);

    let toggle_menu = move |_| {
        set_is_open.update(|open| *open = !*open);
    };

    // Get user email from server URL or display default
    let user_email = move || {
        auth.server_url
            .get()
            .map(|url| {
                // Extract domain from URL for display
                url.replace("https://", "")
                    .replace("http://", "")
                    .split('/')
                    .next()
                    .unwrap_or("User")
                    .to_string()
            })
            .unwrap_or_else(|| "User".to_string())
    };

    // Get user initials for avatar
    let user_initials = move || {
        let email = user_email();
        email
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "U".to_string())
    };

    view! {
        <div class="user-menu">
            <button class="user-avatar" on:click=toggle_menu aria-label="User menu">
                {user_initials}
            </button>

            <Show when=move || is_open.get()>
                <div class="user-menu-dropdown">
                    <div class="user-info">
                        <div class="user-avatar-large">{user_initials}</div>
                        <div class="user-email">{user_email}</div>
                    </div>
                    <div class="menu-divider"></div>
                    <button
                        class="menu-item"
                        on:click=move |_| {
                            auth.logout.run(());
                            navigate.with_value(|nav| nav("/login", Default::default()));
                        }
                    >

                        "Sign out"
                    </button>
                </div>
            </Show>
        </div>
    }
}
