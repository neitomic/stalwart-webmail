use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, path};

// Modules
mod components;
mod contexts;
mod models;
mod pages;
mod services;
mod utils;

// Top-Level pages
use crate::contexts::auth_context::{provide_auth_context, use_auth};
use crate::contexts::email_context::provide_email_context;
use crate::pages::callback::Callback;
use crate::pages::home::Home;
use crate::pages::login::Login;
use crate::pages::not_found::NotFound;

/// An app router which renders the homepage and handles 404's
#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    // Provide auth context (with session restoration)
    provide_auth_context();

    // Provide email context (initializes after auth is ready)
    provide_email_context();

    view! {
        <Html attr:lang="en" attr:dir="ltr" attr:data-theme="light" />

        // sets the document title
        <Title text="Stalwart Webmail" />

        // injects metadata in the <head> of the page
        <Meta charset="UTF-8" />
        <Meta name="viewport" content="width=device-width, initial-scale=1.0" />

        <Router>
            <Routes fallback=|| view! { <NotFound /> }>
                <Route path=path!("/login") view=Login />
                <Route path=path!("/callback") view=Callback />
                <Route path=path!("/") view=ProtectedHome />
            </Routes>
        </Router>
    }
}

/// Protected home route - redirects to login if not authenticated
#[component]
fn ProtectedHome() -> impl IntoView {
    let auth = use_auth();

    view! {
        {move || {
            if auth.is_authenticated.get() {
                view! { <Home /> }.into_any()
            } else {
                view! { <Redirect path="/login" /> }.into_any()
            }
        }}
    }
}
