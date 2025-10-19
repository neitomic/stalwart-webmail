use crate::components::dashboard::DashboardLayout;
use crate::contexts::compose_context::ComposeContext;
use leptos::prelude::*;

/// Home page with dashboard layout
#[component]
pub fn Home() -> impl IntoView {
    // Provide ComposeContext for compose modal
    provide_context(ComposeContext::new());

    view! {
        <ErrorBoundary fallback=|errors| {
            view! {
                <h1>"Uh oh! Something went wrong!"</h1>

                <p>"Errors: "</p>
                <ul>
                    {move || {
                        errors
                            .get()
                            .into_iter()
                            .map(|(_, e)| view! { <li>{e.to_string()}</li> })
                            .collect_view()
                    }}

                </ul>
            }
        }>
            <DashboardLayout />
        </ErrorBoundary>
    }
}
