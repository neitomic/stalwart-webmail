use leptos::prelude::*;

use super::email_list::EmailList;
use super::header::Header;
use super::sidebar::Sidebar;
use super::thread_detail::ThreadDetail;
use crate::components::compose::ComposeModal;
use crate::contexts::email_context::use_email_context;

/// Main dashboard layout component
#[component]
pub fn DashboardLayout() -> impl IntoView {
    let email_ctx = use_email_context();

    view! {
        <div class="dashboard-layout">
            <Header />

            <div class="dashboard-main">
                <Sidebar />

                <main class="dashboard-content">
                    {move || {
                        if email_ctx.selected_thread_id.get().is_some() {
                            view! { <ThreadDetail /> }.into_any()
                        } else {
                            view! { <EmailList /> }.into_any()
                        }
                    }}

                </main>
            </div>

            <ComposeModal />
        </div>
    }
}
