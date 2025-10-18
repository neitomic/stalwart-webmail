use leptos::prelude::*;

use super::email_list::EmailList;
use super::header::Header;
use super::sidebar::Sidebar;

/// Main dashboard layout component
#[component]
pub fn DashboardLayout() -> impl IntoView {
    view! {
        <div class="dashboard-layout">
            <Header />

            <div class="dashboard-main">
                <Sidebar />

                <main class="dashboard-content">
                    <EmailList />
                </main>
            </div>
        </div>
    }
}
