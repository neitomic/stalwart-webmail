use leptos::prelude::*;

use super::search_bar::SearchBar;
use super::user_menu::UserMenu;

/// Top header bar with logo, search, and user menu
#[component]
pub fn Header() -> impl IntoView {
    view! {
        <header class="dashboard-header">
            <div class="header-left">
                <button class="menu-toggle" aria-label="Toggle menu">
                    <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                        <line x1="3" y1="12" x2="21" y2="12"></line>
                        <line x1="3" y1="6" x2="21" y2="6"></line>
                        <line x1="3" y1="18" x2="21" y2="18"></line>
                    </svg>
                </button>
                <div class="logo">
                    <span class="logo-text">"Stalwart Mail"</span>
                </div>
            </div>

            <div class="header-center">
                <SearchBar />
            </div>

            <div class="header-right">
                <UserMenu />
            </div>
        </header>
    }
}
